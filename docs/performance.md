# Linux performance baseline

This baseline describes the earlier GTK/WebKitGTK viewer. It does not measure
the current application.

This is the first prototype baseline and the initial performance gate. Measurements use a release build on Linux with GTK 4.24.1 and WebKitGTK 2.52.6. Each run started a fresh application process with a warm filesystem cache. Window appearance was sampled every 50 ms. Render time ends at WebKit's `Finished` load event. Memory is the app and descendant WebKit processes' proportional set size (PSS), sampled every 250 ms through page load and five seconds afterward. Values below show the observed timing range across two runs and the measured idle/peak PSS from the later run.

## Prototype measurements

| Fixture | Source | Window visible | Markdown conversion | First page load | Peak process-tree PSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| Typical | 90 B, one heading and paragraph | 404–575 ms | 0.5–0.9 ms | 0.79–1.02 s from launch | 218,261 KiB idle / 218,496 KiB peak |
| Large | 1,338,915 B, 10,000 short sections | 255–576 ms | 520–670 ms | 3.75–6.22 s from launch | 493,680 KiB idle / 495,465 KiB peak |
| Mermaid | 109 B, four-node flowchart | 232–896 ms | 10–17 ms | 1.27–2.59 s from launch | 287,440 KiB idle / 308,902 KiB peak |

Page-load time includes process startup, reading and converting the Markdown, and WebKit loading the generated HTML. Mermaid uses its bundled Tiny runtime. The large fixture is synthetic; real documents vary in structure and embedded assets.

## Initial budgets

- Typical document: window visible within 1.5 s, first page load within 1.5 s, peak PSS at or below 256 MiB.
- Large fixture above: first page load within 8 s, peak PSS at or below 512 MiB.
- Mermaid fixture above: first page load within 4 s, peak PSS at or below 384 MiB.

These are initial guardrails based on this prototype. Repeat measurements on target Linux desktops before treating them as cross-machine guarantees. `FEOH_PROFILE=1` prints Markdown conversion and WebKit load timings for a release build.
