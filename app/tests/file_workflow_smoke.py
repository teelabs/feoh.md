#!/usr/bin/env python3
"""Check command-line recent files against the built viewer and isolated settings."""
import os
from pathlib import Path
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target/release/feoh-slint-servo"


def wait_for_recent(path, expected, process):
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline:
        if path.exists():
            recent = [line.removeprefix("recent_file=") for line in path.read_text().splitlines() if line.startswith("recent_file=")]
            if recent == expected:
                return
        if process.poll() is not None:
            raise AssertionError("Viewer exited before saving the expected recent files")
        time.sleep(0.2)
    raise AssertionError("Timed out waiting for the expected recent files")


def main():
    with tempfile.TemporaryDirectory(prefix="feoh-file-workflow-") as directory:
        base = Path(directory)
        docs = base / "documents"
        docs.mkdir()
        files = [docs / "first file.md", docs / "second.md"]
        for file in files:
            file.write_text("# File workflow probe\n", encoding="utf-8")
        env = os.environ.copy()
        env["XDG_CONFIG_HOME"] = str(base / "config")
        settings = base / "config/feoh.md/settings.conf"
        for file, expected in [
            (files[0], [files[0].as_uri()]),
            (files[1], [files[1].as_uri(), files[0].as_uri()]),
            (files[0], [files[0].as_uri(), files[1].as_uri()]),
        ]:
            process = subprocess.Popen([str(BINARY), file.name], cwd=docs, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                wait_for_recent(settings, expected, process)
            finally:
                process.terminate()
                try:
                    process.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
        before = settings.read_bytes()
        failed = subprocess.run([str(BINARY), "missing.md"], cwd=docs, env=env, capture_output=True, timeout=30)
        if failed.returncode == 0 or settings.read_bytes() != before:
            raise AssertionError("An unreadable file changed the saved recent list")
        print("Command-line recent files, ordering, persistence, and failed opens: passed")


if __name__ == "__main__":
    main()
