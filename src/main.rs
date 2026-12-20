use feoh_md::{Theme, render_document};
use gtk::{gio, glib};
use gtk4 as gtk;
use std::{
    cell::{Cell, RefCell},
    env, fs,
    path::{Path, PathBuf},
    rc::Rc,
    time::Instant,
};
use webkit6::prelude::*;

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("org.teelabs.feoh")
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    let launched_at = Instant::now();
    let profile = env::var_os("FEOH_PROFILE").is_some();
    app.connect_activate(move |app| build_ui(app, None, launched_at, profile));
    app.connect_open(move |app, files, _| {
        let initial = files.first().and_then(gio::File::path);
        build_ui(app, initial, launched_at, profile);
    });
    app.run()
}

fn build_ui(app: &gtk::Application, initial: Option<PathBuf>, launched_at: Instant, profile: bool) {
    let title = window_title(initial.as_deref());
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(title)
        .default_width(1000)
        .default_height(760)
        .build();
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    bar.set_margin_top(8);
    bar.set_margin_bottom(8);
    bar.set_margin_start(10);
    bar.set_margin_end(10);
    let open = gtk::Button::with_label("Open");
    let export = gtk::Button::with_label("Export HTML");
    let theme = gtk::DropDown::from_strings(&["System", "GitHub Light", "GitHub Dark"]);
    bar.append(&open);
    bar.append(&export);
    bar.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    bar.append(&gtk::Label::new(Some("Theme")));
    bar.append(&theme);
    root.append(&bar);
    let current: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));
    let view = webkit6::WebView::new();
    view.set_hexpand(true);
    view.set_vexpand(true);
    let render_started: Rc<RefCell<Option<Instant>>> = Rc::new(RefCell::new(None));
    if profile {
        let render_started = render_started.clone();
        let first_render = Rc::new(RefCell::new(true));
        view.connect_load_changed(move |_, event| {
            eprintln!("feoh.profile webview_event={event:?}");
            if event == webkit6::LoadEvent::Finished
                && let Some(started) = render_started.borrow_mut().take()
            {
                let render_ms = started.elapsed().as_secs_f64() * 1000.0;
                let mut first = first_render.borrow_mut();
                if *first {
                    eprintln!(
                        "feoh.profile startup_to_first_render_ms={:.1} render_ms={:.1}",
                        launched_at.elapsed().as_secs_f64() * 1000.0,
                        render_ms
                    );
                    *first = false;
                } else {
                    eprintln!("feoh.profile render_ms={render_ms:.1}");
                }
            }
        });
    }
    view.connect_decide_policy({
        let current = current.clone();
        move |_, decision, kind| {
            if matches!(
                kind,
                webkit6::PolicyDecisionType::NavigationAction
                    | webkit6::PolicyDecisionType::NewWindowAction
            ) && let Some(nav) = decision.downcast_ref::<webkit6::NavigationPolicyDecision>()
                && let Some(action) = nav.navigation_action()
                && action.navigation_type() == webkit6::NavigationType::LinkClicked
                && let Some(uri) = action.request().and_then(|r| r.uri())
            {
                let target = uri.as_str();
                if target.starts_with('#') {
                    decision.use_();
                    return true;
                }
                if let Ok(parsed) = url::Url::parse(target) {
                    if matches!(parsed.scheme(), "http" | "https" | "mailto") {
                        let _ = gio::AppInfo::launch_default_for_uri(
                            target,
                            None::<&gio::AppLaunchContext>,
                        );
                    } else if parsed.scheme() == "file" && parsed.fragment().is_some() {
                        let target_path = parsed
                            .to_file_path()
                            .ok()
                            .and_then(|p| p.canonicalize().ok());
                        let source_path = current
                            .borrow()
                            .as_ref()
                            .and_then(|p| p.canonicalize().ok());
                        if target_path.is_some() && target_path == source_path {
                            decision.use_();
                            return true;
                        }
                    }
                }
                decision.ignore();
                return true;
            }
            false
        }
    });
    root.append(&view);
    window.set_child(Some(&root));
    let selected_theme: Rc<RefCell<Option<Theme>>> = Rc::new(RefCell::new(None));
    let monitors: Rc<RefCell<Vec<gio::FileMonitor>>> = Rc::new(RefCell::new(Vec::new()));
    let system_color_scheme = Rc::new(system_color_scheme_settings());
    let render = {
        let view = view.clone();
        let window = window.clone();
        let current = current.clone();
        let selected_theme = selected_theme.clone();
        let system_color_scheme = system_color_scheme.clone();
        let monitors = monitors.clone();
        let render_started = render_started.clone();
        move |path: &Path| {
            let render_begin = Instant::now();
            match fs::read_to_string(path).and_then(|md| {
                render_document(
                    &md,
                    path,
                    resolve_theme(
                        *selected_theme.borrow(),
                        system_color_scheme.as_ref().as_ref(),
                    ),
                )
                .map_err(std::io::Error::other)
            }) {
                Ok(page) => {
                    let base = path
                        .parent()
                        .unwrap_or_else(|| Path::new("."))
                        .canonicalize()
                        .unwrap_or_else(|_| {
                            path.parent()
                                .unwrap_or_else(|| Path::new("."))
                                .to_path_buf()
                        });
                    let uri = gio::File::for_path(path).uri();
                    if profile {
                        eprintln!(
                            "feoh.profile markdown_render_ms={:.1}",
                            render_begin.elapsed().as_secs_f64() * 1000.0
                        );
                        *render_started.borrow_mut() = Some(render_begin);
                    }
                    view.load_html(page.html(), Some(uri.as_str()));
                    window.set_title(Some(&window_title(Some(path))));
                    *current.borrow_mut() = Some(path.to_path_buf());
                    monitors.borrow_mut().clear();
                    {
                        if let Ok(monitor) = gio::File::for_path(&base).monitor_directory(
                            gio::FileMonitorFlags::WATCH_MOVES,
                            None::<&gio::Cancellable>,
                        ) {
                            let watched = path.file_name().map(|n| n.to_os_string());
                            let current = current.clone();
                            let view = view.clone();
                            let selected_theme = selected_theme.clone();
                            let system_color_scheme = system_color_scheme.clone();
                            let render_started = render_started.clone();
                            let pending = Rc::new(Cell::new(false));
                            monitor.connect_changed(move |_, file, other_file, _| {
                                let matches =
                                    [Some(file), other_file]
                                        .into_iter()
                                        .flatten()
                                        .any(|changed| {
                                            changed.basename().as_deref().and_then(Path::file_name)
                                                == watched.as_deref()
                                        });
                                if matches && !pending.replace(true) {
                                    let Some(source) = current.borrow().clone() else {
                                        pending.set(false);
                                        return;
                                    };
                                    let view = view.clone();
                                    let selected_theme = selected_theme.clone();
                                    let system_color_scheme = system_color_scheme.clone();
                                    let pending = pending.clone();
                                    let render_started = render_started.clone();
                                    let profile = profile;
                                    glib::timeout_add_local_once(
                                        std::time::Duration::from_millis(120),
                                        move || {
                                            let render_begin = Instant::now();
                                            pending.set(false);
                                            if let Ok(md) = fs::read_to_string(&source)
                                                && let Ok(page) = render_document(
                                                    &md,
                                                    &source,
                                                    resolve_theme(
                                                        *selected_theme.borrow(),
                                                        system_color_scheme.as_ref().as_ref(),
                                                    ),
                                                )
                                            {
                                                if profile {
                                                    *render_started.borrow_mut() =
                                                        Some(render_begin);
                                                }
                                                let uri = gio::File::for_path(&source).uri();
                                                view.load_html(page.html(), Some(uri.as_str()));
                                            }
                                        },
                                    );
                                }
                            });
                            monitors.borrow_mut().push(monitor);
                        }
                    }
                }
                Err(err) => eprintln!("Could not render {}: {err}", path.display()),
            }
        }
    };
    let render = Rc::new(render);
    open.connect_clicked({
        let window = window.clone();
        let render = render.clone();
        move |_| {
            if profile {
                eprintln!("feoh.profile file_dialog_requested");
            }
            let dialog = gtk::FileDialog::new();
            let filter = gtk::FileFilter::new();
            filter.add_mime_type("text/markdown");
            filter.add_pattern("*.md");
            filter.add_pattern("*.markdown");
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            filters.append(&filter);
            dialog.set_filters(Some(&filters));
            let render = render.clone();
            dialog.open(
                Some(&window),
                None::<&gio::Cancellable>,
                move |result| match result {
                    Ok(file) => {
                        if let Some(path) = file.path() {
                            render(&path);
                        }
                    }
                    Err(error) if profile => {
                        eprintln!("feoh.profile file_dialog_error={error}");
                    }
                    Err(_) => {}
                },
            );
        }
    });
    theme.connect_selected_notify({
        let current = current.clone();
        let render = render.clone();
        let selected_theme = selected_theme.clone();
        move |dropdown| {
            *selected_theme.borrow_mut() = match dropdown.selected() {
                1 => Some(Theme::Light),
                2 => Some(Theme::Dark),
                _ => None,
            };
            render_current_path(&current, |path| render(path));
        }
    });
    if let Some(settings) = gtk::Settings::default() {
        settings.connect_gtk_interface_color_scheme_notify({
            let current = current.clone();
            let theme = theme.clone();
            let render = render.clone();
            move |_| {
                if theme.selected() == 0 {
                    render_current_path(&current, |path| render(path));
                }
            }
        });
    }
    if let Some(settings) = system_color_scheme.as_ref().as_ref() {
        let current = current.clone();
        let theme = theme.clone();
        let render = Rc::downgrade(&render);
        settings.connect_changed(Some("color-scheme"), move |_, _| {
            if theme.selected() == 0
                && let Some(render) = render.upgrade()
            {
                render_current_path(&current, |path| render(path));
            }
        });
    }
    export.connect_clicked({
        let window = window.clone();
        let current = current.clone();
        let selected_theme = selected_theme.clone();
        let system_color_scheme = system_color_scheme.clone();
        move |_| {
            let Some(source) = current.borrow().clone() else {
                return;
            };
            let dialog = gtk::FileDialog::new();
            dialog.set_initial_name(Some("preview.html"));
            let selected_theme = selected_theme.clone();
            let system_color_scheme = system_color_scheme.clone();
            dialog.save(Some(&window), None::<&gio::Cancellable>, move |result| {
                if let Ok(file) = result
                    && let Some(output) = file.path()
                    && let Ok(md) = fs::read_to_string(&source)
                    && let Ok(page) = render_document(
                        &md,
                        &source,
                        resolve_theme(
                            *selected_theme.borrow(),
                            system_color_scheme.as_ref().as_ref(),
                        ),
                    )
                    && let Err(e) = page.export_to(&output)
                {
                    eprintln!("Export failed: {e}");
                }
            });
        }
    });
    let needs_picker = initial.is_none();
    window.present();
    if let Some(path) = initial {
        render(&path);
    } else if needs_picker {
        let open = open.clone();
        glib::idle_add_local_once(move || open.emit_clicked());
    }
}

fn window_title(path: Option<&Path>) -> String {
    path.and_then(Path::file_name)
        .map(|name| format!("{} — FeOH.md", name.to_string_lossy()))
        .unwrap_or_else(|| "FeOH.md".to_owned())
}

fn system_color_scheme_settings() -> Option<gio::Settings> {
    let schema =
        gio::SettingsSchemaSource::default()?.lookup("org.gnome.desktop.interface", true)?;
    schema
        .has_key("color-scheme")
        .then(|| gio::Settings::new_full(&schema, None::<&gio::SettingsBackend>, None))
}

fn resolve_theme(
    override_theme: Option<Theme>,
    system_color_scheme: Option<&gio::Settings>,
) -> Theme {
    if let Some(theme) = override_theme {
        return theme;
    }
    if let Some(settings) = system_color_scheme {
        match settings.string("color-scheme").as_str() {
            "prefer-dark" => return Theme::Dark,
            "prefer-light" => return Theme::Light,
            _ => {}
        }
    }
    gtk::Settings::default()
        .map(|settings| match settings.gtk_interface_color_scheme() {
            gtk::InterfaceColorScheme::Dark => Theme::Dark,
            _ => Theme::Light,
        })
        .unwrap_or(Theme::Light)
}

fn render_current_path(current: &RefCell<Option<PathBuf>>, render: impl FnOnce(&Path)) {
    let path = current.borrow().clone();
    if let Some(path) = path {
        render(&path);
    }
}

#[cfg(test)]
mod tests {
    use super::render_current_path;
    use std::{cell::RefCell, path::PathBuf};

    #[test]
    fn render_current_path_releases_borrow_before_rendering() {
        let current = RefCell::new(Some(PathBuf::from("fixture.md")));

        render_current_path(&current, |_| {
            *current.borrow_mut() = Some(PathBuf::from("updated.md"));
        });

        assert_eq!(
            current.borrow().as_deref(),
            Some(std::path::Path::new("updated.md"))
        );
    }
}
