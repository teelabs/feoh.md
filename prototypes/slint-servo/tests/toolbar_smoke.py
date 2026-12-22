#!/usr/bin/env python3
"""Exercise the actual iteration window on X11; requires python-xlib and Pillow."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile
import time

from PIL import Image, ImageChops
from Xlib import X, display
from Xlib.ext import xtest

ROOT = Path(__file__).resolve().parents[1]


def foreground_bounds(image, box, background):
    x0, y0, x1, y1 = box
    points = [
        (x, y)
        for y in range(y0, y1)
        for x in range(x0, x1)
        if sum(abs(a - b) for a, b in zip(image.getpixel((x, y)), background)) > 150
    ]
    if not points:
        raise AssertionError(f"No foreground pixels in {box}")
    return min(x for x, _ in points), min(y for _, y in points), max(x for x, _ in points), max(y for _, y in points)


def check_toolbar(image):
    width, height = image.size
    if width < 1100 or height < 500:
        raise AssertionError(f"Window too small for toolbar check: {width}x{height}")
    controls = (("Open", 186, 82), ("Export", 276, 84),
                ("Zoom out", width - 377, 110), ("Zoom in", width - 219, 102),
                ("Settings", width - 109, 90))
    for label, left, control_width in controls:
        background = image.getpixel((left + 7, 30))
        x0, y0, x1, y1 = foreground_bounds(image, (left + 10, 15, left + 28, 45), background)
        if y1 - y0 + 1 > 18 or abs((y0 + y1) / 2 - 29.5) > 2:
            raise AssertionError(f"{label} icon is not centered inside an 18-pixel box: {(x0, y0, x1, y1)}")
        if label.startswith("Zoom"):
            _, _, label_end, _ = foreground_bounds(image, (left + 35, 17, left + control_width - 2, 44), background)
            if left + control_width - 1 - label_end < 7:
                raise AssertionError(f"{label} label lacks right padding")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--capture-dir", type=Path, help="Save captured window images here")
    args = parser.parse_args()
    if args.capture_dir:
        args.capture_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="feoh-toolbar-smoke-") as config:
        env = os.environ.copy()
        env["XDG_CONFIG_HOME"] = config
        process = subprocess.Popen([str(ROOT / "target/release/feoh-slint-servo"),
                                    str(ROOT / "examples/preview-sample.md")], env=env)
        try:
            d = display.Display()
            root = d.screen().root
            clients_atom = d.intern_atom("_NET_CLIENT_LIST")
            pid_atom = d.intern_atom("_NET_WM_PID")
            win = None
            deadline = time.monotonic() + 150
            while time.monotonic() < deadline and process.poll() is None:
                clients = root.get_full_property(clients_atom, X.AnyPropertyType)
                for wid in clients.value if clients else []:
                    candidate = d.create_resource_object("window", int(wid))
                    pid = candidate.get_full_property(pid_atom, X.AnyPropertyType)
                    if pid and int(pid.value[0]) == process.pid:
                        win = candidate
                        break
                if win:
                    break
                time.sleep(1)
            if win is None:
                raise AssertionError("The application window did not appear")
            time.sleep(10)

            def capture(name):
                geom = win.get_geometry()
                raw = win.get_image(0, 0, geom.width, geom.height, X.ZPixmap, 0xffffffff)
                image = Image.frombytes("RGB", (geom.width, geom.height), raw.data, "raw", "BGRX")
                if args.capture_dir:
                    image.save(args.capture_dir / name)
                return image

            def click(x, y):
                loc = root.translate_coords(win, x, y)
                xtest.fake_input(d, X.MotionNotify, x=loc.x, y=loc.y)
                xtest.fake_input(d, X.ButtonPress, 1)
                xtest.fake_input(d, X.ButtonRelease, 1)
                d.sync()
                time.sleep(2)

            before = capture("toolbar.png")
            check_toolbar(before)
            old_pointer = root.query_pointer()
            try:
                click(430, 30)
                menu = capture("theme-menu.png")
                area = (368, 50, 558, 380)
                if not ImageChops.difference(before.crop(area), menu.crop(area)).getbbox():
                    raise AssertionError("Theme menu did not open")
                click(430, 145)
                selected = capture("theme-selected.png")
                if not ImageChops.difference(before.crop((378, 17, 475, 43)), selected.crop((378, 17, 475, 43))).getbbox():
                    raise AssertionError("Theme selection did not change the selector label")
                if not ImageChops.difference(menu.crop(area), selected.crop(area)).getbbox():
                    raise AssertionError("Theme menu did not close after selection")
            finally:
                xtest.fake_input(d, X.MotionNotify, x=old_pointer.root_x, y=old_pointer.root_y)
                d.sync()
            print("Toolbar icon centers, zoom padding, and theme menu: passed")
        finally:
            process.terminate()
            try:
                process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


if __name__ == "__main__":
    main()
