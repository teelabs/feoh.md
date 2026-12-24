#!/usr/bin/env python3
"""Exercise cursor, scrollbars and TOC in the real X11 reader window."""
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import time

from PIL import Image, ImageChops
from Xlib import X, display
from Xlib.ext import xtest

ROOT = Path(__file__).resolve().parents[1]


def main():
    with tempfile.TemporaryDirectory(prefix="feoh-reader-smoke-") as directory:
        base = Path(directory)
        document = base / "reader-smoke.md"
        document.write_text(
            "# Reader probe\n\n[Pointer link](https://example.com)\n\n```text\n"
            + "".join(f"{i:03d}|" for i in range(300))
            + "\n```\n\n```text\n"
            + "".join(f"{i:03d}|" for i in range(300, 600))
            + "\n```\n\n<h2 id=\"empty-probe\"></h2>\n\n"
            + "<details><summary>Hidden probe</summary><h2 id=\"hidden-probe\">Hidden heading</h2></details>\n\n"
            + "".join(f"## Section {i:02}\n\n" + "Content for scrolling. " * 12 + "\n\n" for i in range(1, 36)),
            encoding="utf-8",
        )
        env = os.environ.copy()
        env["XDG_CONFIG_HOME"] = str(base / "config")
        process = subprocess.Popen([str(ROOT / "target/release/feoh-slint-servo"), str(document)], env=env)
        d = display.Display()
        d.xfixes_query_version()
        root = d.screen().root
        old_pointer = root.query_pointer()
        try:
            clients_atom = d.intern_atom("_NET_CLIENT_LIST")
            pid_atom = d.intern_atom("_NET_WM_PID")
            deadline = time.monotonic() + 150
            window = None
            while time.monotonic() < deadline and process.poll() is None:
                clients = root.get_full_property(clients_atom, X.AnyPropertyType)
                for wid in clients.value if clients else []:
                    candidate = d.create_resource_object("window", int(wid))
                    pid = candidate.get_full_property(pid_atom, X.AnyPropertyType)
                    if pid and int(pid.value[0]) == process.pid:
                        window = candidate
                        break
                if window:
                    break
                time.sleep(1)
            if window is None:
                raise AssertionError("Reader window did not appear")
            time.sleep(8)
            icon = window.get_full_property(d.intern_atom("_NET_WM_ICON"), X.AnyPropertyType)
            if icon is None or len(icon.value) < 3 or not icon.value[0] or not icon.value[1]:
                raise AssertionError("Application window icon is missing")
            geometry = window.get_geometry()
            if geometry.width < 1300 or geometry.height < 680:
                raise AssertionError(f"Reader window is too small: {geometry.width}x{geometry.height}")
            content_shift = (geometry.width - 1366) // 2
            origin = root.translate_coords(window, 0, 0)

            def move(x, y):
                xtest.fake_input(d, X.MotionNotify, x=origin.x + x, y=origin.y + y)
                d.sync()
                time.sleep(1)

            def click(x, y):
                move(x, y)
                xtest.fake_input(d, X.ButtonPress, 1)
                d.sync()
                time.sleep(0.1)
                xtest.fake_input(d, X.ButtonRelease, 1)
                d.sync()
                time.sleep(2)

            def drag(start_x, start_y, end_x, end_y):
                move(start_x, start_y)
                xtest.fake_input(d, X.ButtonPress, 1)
                d.sync()
                time.sleep(0.2)
                xtest.fake_input(d, X.MotionNotify, x=origin.x + end_x, y=origin.y + end_y)
                d.sync()
                time.sleep(0.2)
                xtest.fake_input(d, X.ButtonRelease, 1)
                d.sync()
                time.sleep(2)

            def cursor(x, y):
                move(x, y)
                image = d.xfixes_get_cursor_image(root)
                return hashlib.sha256(repr(image.cursor_image).encode()).digest()

            def capture():
                raw = window.get_image(0, 0, geometry.width, geometry.height, X.ZPixmap, 0xFFFFFFFF)
                return Image.frombytes("RGB", (geometry.width, geometry.height), raw.data, "raw", "BGRX")

            def selected_row(image):
                selected = {(32, 60, 91), (232, 241, 253)}
                rows = [y for y in range(120, geometry.height - 46) if image.getpixel((35, y)) in selected]
                if len(rows) < 10:
                    raise AssertionError("The active TOC item is not visible")
                return rows[0]

            click(geometry.width - 18, 135)
            click(340 + content_shift, 524)  # Open the disclosure containing a heading.
            click(100, 175)
            if not 155 <= selected_row(capture()) <= 165:
                raise AssertionError("TOC did not follow the opened disclosure heading")
            click(geometry.width - 18, 135)
            click(340 + content_shift, 524)  # Close it again and invalidate the heading cache.
            click(100, 210)
            if not 189 <= selected_row(capture()) <= 199:
                raise AssertionError("TOC selection does not match the visible heading after empty and hidden headings")
            click(geometry.width - 18, 135)
            pointer = cursor(205, 30)  # The shell Open button uses Slint's pointer cursor.
            normal = cursor(1050 + content_shift, 239)
            link = cursor(350 + content_shift, 239)
            cursor(1050 + content_shift, 239)
            copy = cursor(1215 + content_shift, 291)
            if normal == pointer or link != pointer or copy != pointer:
                raise AssertionError("Link or Copy cursor did not immediately match the pointer cursor")

            before = capture()
            top_row = selected_row(before)
            move(500 + content_shift, 430)  # Select the second visible overflow area.
            move(1100 + content_shift, 500)  # Crossing document content must retain that selection.
            drag(280, geometry.height - 42, geometry.width - 116, geometry.height - 42)
            horizontal = capture()
            if not ImageChops.difference(before.crop((330 + content_shift, 415, 1150 + content_shift, 450)), horizontal.crop((330 + content_shift, 415, 1150 + content_shift, 450))).getbbox():
                raise AssertionError("Horizontal scrollbar did not scroll the selected second code block")
            if ImageChops.difference(before.crop((330 + content_shift, 310, 1150 + content_shift, 345)), horizontal.crop((330 + content_shift, 310, 1150 + content_shift, 345))).getbbox():
                raise AssertionError("Horizontal scrollbar moved the first code block instead")

            drag(geometry.width - 18, 150, geometry.width - 18, geometry.height - 61)
            bottom = capture()
            bottom_row = selected_row(bottom)
            if not ImageChops.difference(horizontal.crop((300, 140, 1200, 640)), bottom.crop((300, 140, 1200, 640))).getbbox():
                raise AssertionError("Vertical scrollbar did not move the document")
            if not ImageChops.difference(horizontal.crop((20, 120, 210, 660)), bottom.crop((20, 120, 210, 660))).getbbox():
                raise AssertionError("TOC did not follow the active heading")
            if bottom_row == top_row:
                raise AssertionError("TOC selection did not move down")
            click(geometry.width - 18, 135)
            if abs(selected_row(capture()) - top_row) > 2:
                raise AssertionError("TOC did not follow the active heading back up")
            move(800, 450)
            for _ in range(8):
                xtest.fake_input(d, X.ButtonPress, 5)
                xtest.fake_input(d, X.ButtonRelease, 5)
                d.sync()
                time.sleep(0.1)
            time.sleep(2)
            if selected_row(capture()) <= top_row:
                raise AssertionError("TOC did not follow mouse-wheel scrolling")
            print("Reader cursor, horizontal and vertical scrollbars, and TOC following: passed")
        finally:
            xtest.fake_input(d, X.MotionNotify, x=old_pointer.root_x, y=old_pointer.root_y)
            d.sync()
            process.terminate()
            try:
                process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()


if __name__ == "__main__":
    main()
