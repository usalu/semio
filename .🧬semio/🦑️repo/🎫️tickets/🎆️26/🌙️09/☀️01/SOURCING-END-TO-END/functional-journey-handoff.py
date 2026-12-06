from pathlib import Path
import json
import os
import re
import signal
import shutil
import subprocess
import sys
import time
import unittest
from urllib.parse import urlsplit

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
NAME = "sourcing-dev-after-contained-retry-2026-12-05-0140"
PREFIX = GENERATED / NAME
OUT = GENERATED / "functional-journeys-contained-retry-0140"
BROWSER = GENERATED / "sourcing-dev-browser.json"
HTTP = GENERATED / "sourcing-dev-http-ready.json"


def valid_url(value):
    if not isinstance(value, str) or not re.fullmatch(r"http://127\.0\.0\.1:[1-9][0-9]{3,4}/", value):
        return False
    try:
        return 1024 <= urlsplit(value).port <= 65535
    except ValueError:
        return False


def valid_receipts(http, browser):
    if not isinstance(http, dict) or not isinstance(browser, dict):
        return False
    url = http.get("url")
    if not valid_url(url) or http.get("status") != 200 or browser.get("url") != url:
        return False
    activated = browser.get("activated")
    outcomes = browser.get("outcomes")
    if not isinstance(activated, list) or not isinstance(outcomes, list):
        return False
    try:
        plugins = {x["pluginId"]: x["artifactSha256"] for x in activated}
        languages = {x["locale"]: x for x in outcomes}
        return (len(activated) == len(plugins) == 4 and set(plugins) == {"sourcing", "sourcing-module-slabs", "sourcing-module-windows", "sourcing-module-beams"}
                and all(isinstance(d, str) and re.fullmatch(r"[0-9a-f]{64}", d) for d in plugins.values())
                and len(outcomes) == len(languages) == 2
                and all(languages[locale].get("ready") is True and languages[locale].get("panels") == panels for locale, panels in (("en-US", ["Pool", "Curated", "Preview", "Grid"]), ("de-DE", ["Pool", "Kuratiert", "Vorschau", "Raster"]))))
    except (KeyError, TypeError):
        return False


def fresh(paths, baseline_ns):
    return all(path.is_file() and path.stat().st_mtime_ns >= baseline_ns for path in paths)


def processes():
    result = subprocess.run(["ps", "-axo", "pid=,stat=,command="], capture_output=True, text=True, check=True)
    rows = {}
    for line in result.stdout.splitlines():
        parts = line.strip().split(None, 2)
        if len(parts) == 3 and parts[0].isdigit() and not parts[1].startswith("Z"):
            rows[int(parts[0])] = parts[2]
    return rows


def pid_file(path):
    value = path.read_text().strip()
    if not re.fullmatch(r"[1-9][0-9]{0,8}", value):
        raise ValueError("Invalid launch PID")
    return int(value)


def watch(gate=None):
    OUT.mkdir(exist_ok=False)
    print("Claimed isolated handoff output", flush=True)
    deadline = time.monotonic() + 21600
    observed = None
    while time.monotonic() < deadline:
        if PREFIX.with_suffix(".exit").exists():
            raise RuntimeError("Target launch terminated before handoff")
        dev_pid_file = PREFIX.with_suffix(".pid")
        browser_pid_file = Path(str(PREFIX) + "-browser-observer.pid")
        if not dev_pid_file.is_file():
            if BROWSER.exists() or HTTP.exists():
                raise RuntimeError("Readiness file precedes target launch")
            time.sleep(1)
            continue
        if not browser_pid_file.is_file():
            if BROWSER.exists():
                raise RuntimeError("Browser receipt precedes target observer")
            time.sleep(1)
            continue
        dev_baseline = dev_pid_file.stat().st_mtime_ns
        browser_baseline = browser_pid_file.stat().st_mtime_ns
        dev_pid, browser_pid = pid_file(dev_pid_file), pid_file(browser_pid_file)
        current = processes()
        dev_command = current.get(dev_pid, "")
        if "relaunch-sourcing-serial.py" not in dev_command or str(PREFIX) not in dev_command:
            raise RuntimeError("Target launch PID is not the expected live process")
        observers = {pid: cmd for pid, cmd in current.items() if "wait-sourcing-browser-ready.py" in cmd and str(GENERATED) in cmd}
        expected = observers.get(browser_pid, "")
        if expected and str(PREFIX.with_suffix(".exit")) in expected:
            if set(observers) != {browser_pid}:
                raise RuntimeError("Ambiguous browser observers")
            if observed is None:
                if BROWSER.exists():
                    raise RuntimeError("Browser receipt existed before observer authentication")
                observed = (dev_pid, browser_pid, dev_baseline, browser_baseline)
        if observed is not None and observed != (dev_pid, browser_pid, dev_baseline, browser_baseline):
            raise RuntimeError("Launch identity changed")
        if BROWSER.exists():
            if observed is not None and set(observers) == {browser_pid}:
                time.sleep(1)
                continue
            if observed is None or observers or not fresh([HTTP], dev_baseline) or not fresh([BROWSER], browser_baseline):
                raise RuntimeError("Browser receipt lacks fresh authenticated observer provenance")
            try:
                http = json.loads(HTTP.read_text())
                browser = json.loads(BROWSER.read_text())
            except (OSError, ValueError):
                raise RuntimeError("Invalid readiness receipt") from None
            if not valid_receipts(http, browser):
                raise RuntimeError("Readiness receipt failed validation")
            port = urlsplit(http["url"]).port
            log = PREFIX.with_suffix(".log").read_text(errors="replace")
            pattern = rf"\[dev\] serving sourcing[^\r\n]*? at http://(?:127\.0\.0\.1|localhost|0\.0\.0\.0):{port}\b"
            if not re.search(pattern, log):
                raise RuntimeError("HTTP origin does not match target launch log")
            if gate is not None and not gate():
                time.sleep(1)
                continue
            print("Authenticated fresh startup receipt and live launch; running English and German journeys", flush=True)
            env = dict(os.environ, SOURCING_URL=http["url"], LANGS="en de", JOURNEY_OUTPUT=str(OUT / "results"))
            shell = shutil.which("sh")
            if not shell:
                raise RuntimeError("Native shell is unavailable for the existing journey runner")
            with (OUT / "runner.log").open("x") as output:
                runner = subprocess.Popen([shell, str(TICKET / "run-all-journeys.sh")], env=env, stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
                try:
                    status = runner.wait(timeout=10800)
                except subprocess.TimeoutExpired:
                    if os.name == "posix":
                        os.killpg(runner.pid, signal.SIGTERM)
                    else:
                        runner.terminate()
                    try:
                        runner.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        if os.name == "posix":
                            os.killpg(runner.pid, signal.SIGKILL)
                        else:
                            runner.kill()
                        runner.wait()
                    raise RuntimeError("Journey runner timed out") from None
            print(f"Journey runner exit {status}", flush=True)
            return status
        if observed is not None and browser_pid not in current:
            raise RuntimeError("Authenticated browser observer exited without a receipt")
        time.sleep(1)
    raise RuntimeError("Timed out waiting for authenticated startup")


class Preflight(unittest.TestCase):
    def test_receipts(self):
        http = {"url": "http://127.0.0.1:6081/", "status": 200}
        browser = {"url": http["url"], "activated": [{"pluginId": x, "artifactSha256": "a" * 64} for x in ("sourcing", "sourcing-module-slabs", "sourcing-module-windows", "sourcing-module-beams")], "outcomes": [{"locale": "en-US", "ready": True, "panels": ["Pool", "Curated", "Preview", "Grid"]}, {"locale": "de-DE", "ready": True, "panels": ["Pool", "Kuratiert", "Vorschau", "Raster"]}]}
        self.assertTrue(valid_receipts(http, browser))
        for bad in ("http://localhost:6081/", "http://127.0.0.1:99999/", "http://127.0.0.1:6081/?x=1", "http://127.0.0.1:6081@evil/"):
            self.assertFalse(valid_url(bad))
        browser["outcomes"].pop()
        self.assertFalse(valid_receipts(http, browser))
        self.assertFalse(valid_receipts([], {}))

    def test_freshness(self):
        self.assertFalse(fresh([TICKET / "nonexistent-handoff-test"], 0))
        self.assertFalse(fresh([Path(__file__)], time.time_ns() + 1_000_000_000))
        self.assertTrue(fresh([Path(__file__)], 0))


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        unittest.main(argv=[sys.argv[0]])
    elif len(sys.argv) == 1:
        try:
            raise SystemExit(watch())
        except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
            print(f"Handoff stopped: {type(error).__name__}: {error}", flush=True)
            raise SystemExit(1)
    else:
        raise SystemExit("Usage: functional-journey-handoff.py [--self-test]")
