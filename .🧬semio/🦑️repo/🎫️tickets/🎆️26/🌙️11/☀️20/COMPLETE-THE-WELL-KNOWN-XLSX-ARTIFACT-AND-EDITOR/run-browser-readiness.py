import argparse
import os
from pathlib import Path
import re
import subprocess
import time
from urllib.request import urlopen


def main():
    """🎬️ Run the formula-cache and localized clipboard checks on the built playground."""
    parser = argparse.ArgumentParser()
    parser.add_argument("url")
    parser.add_argument("--build-log", default="browser-current-local.log")
    parser.add_argument("--array-cancel", action="store_true")
    parser.add_argument("--array-archive", action="store_true")
    parser.add_argument("--localized-text", action="store_true")
    parser.add_argument("--workflow-matrix", action="store_true")
    parser.add_argument("--viewport-workload", action="store_true")
    parser.add_argument("--viewport-text-workload", action="store_true")
    parser.add_argument("--viewport-expanded", action="store_true")
    parser.add_argument("--paste-workload", action="store_true")
    parser.add_argument("--paste-expanded", action="store_true")
    parser.add_argument("--mobile", action="store_true")
    parser.add_argument("--wasm-default", action="store_true")
    parser.add_argument("--only", action="append", default=[])
    parser.add_argument("--memory", type=int, default=1024)
    parser.add_argument("--result-prefix", default="browser-current")
    args = parser.parse_args()
    ticket = Path(__file__).parent
    generated = ticket / "🗑️generated"
    build = generated / args.build_log
    initial_url = None if args.url == "auto" else args.url
    locale_options = ["--localized-text"] if args.localized_text else []
    outcomes = (
        ("cell-presentation", "e2e-cell-presentation.ts", [args.url]),
        ("formula-cache", "e2e-formula-cache.ts", [args.url]),
        ("clipboard-en", "e2e-clipboard.ts", ["en", args.url, *locale_options]),
        ("clipboard-de", "e2e-clipboard.ts", ["de", args.url, *locale_options]),
        ("typed-clipboard", "e2e-typed-clipboard.ts", [args.url]),
        ("strict-workbook", "e2e-worksheet-windows.ts", ["de", args.url, "--strict"]),
        ("base-workbook", "e2e-worksheet-windows.ts", ["en", args.url, "--base"]),
    )
    if args.array_cancel:
        outcomes += (("array-cancel", "e2e-array-cancel.ts", ["en", args.url]),)
    if args.array_archive:
        outcomes += (("array-archive", "e2e-array-cancel.ts", ["en", args.url, "--archive"]),)
    if args.viewport_workload:
        outcomes += (("viewport-workload", "e2e-viewport-workload.ts", [args.url]),)
    if args.viewport_text_workload:
        outcomes += (("viewport-text-workload", "e2e-viewport-workload.ts", [args.url, "--shared-strings"]),)
    if args.viewport_expanded:
        outcomes += (
            ("viewport-expanded", "e2e-viewport-workload.ts", [args.url, "--expanded", "--direct-picker"]),
            ("viewport-text-expanded", "e2e-viewport-workload.ts", [args.url, "--expanded", "--shared-strings", "--direct-picker"]),
        )
    if args.paste_workload:
        outcomes += (("paste-workload", "e2e-paste-workload.ts", [args.url]),)
        outcomes += (("paste-workload-vacant", "e2e-paste-workload.ts", [args.url, "--vacant"]),)
    if args.paste_expanded:
        outcomes += (
            ("paste-expanded", "e2e-paste-workload.ts", [args.url, "--expanded"]),
            ("paste-vacant-expanded", "e2e-paste-workload.ts", [args.url, "--expanded", "--vacant"]),
        )
    if args.mobile:
        outcomes += (("cell-presentation-mobile", "e2e-cell-presentation.ts", [args.url, "--mobile"]),)
    if args.workflow_matrix:
        outcomes += tuple(
            (f"{journey}-{locale}", f"e2e-{journey}.ts", [locale, args.url])
            for journey in ("journey", "features")
            for locale in ("en", "de")
        )
    unknown = set(args.only) - {name for name, _, _ in outcomes}
    if unknown:
        parser.error("unknown browser journey: " + ", ".join(sorted(unknown)))
    if args.only:
        outcomes = tuple(outcome for outcome in outcomes if outcome[0] in args.only)
    url = initial_url
    log_position = 0
    remainder = b""
    endpoint_pattern = re.compile(rb"\[dev\] serving stdio-xlsx for agent [^\r\n]+ at http://(?:127\.0\.0\.1|0\.0\.0\.0):([0-9]+)")
    exit_pattern = re.compile(rb"\[xlsx-replay\] exit (-?[0-9]+)")
    while True:
        if url is not None:
            try:
                with urlopen(url, timeout=3) as response:
                    if response.status == 200 and "text/html" in response.headers.get("Content-Type", ""):
                        break
            except OSError:
                pass
        if not build.exists():
            time.sleep(5)
            continue
        if build.stat().st_size < log_position:
            log_position, remainder = 0, b""
            url = initial_url
        with build.open("rb") as stream:
            stream.seek(log_position)
            while chunk := stream.read(65_536):
                data = remainder + chunk
                complete, separator, remainder = data.rpartition(b"\n")
                if not separator:
                    remainder = data[-4096:]
                    continue
                remainder = remainder[-4096:]
                if initial_url is None:
                    for endpoint in endpoint_pattern.finditer(complete):
                        url = "http://127.0.0.1:" + endpoint[1].decode("ascii") + "/"
                if exit_pattern.search(complete):
                    raise SystemExit("Browser source-cut build stopped before serving XLSX")
            log_position = stream.tell()
            stream.seek(max(0, log_position - 16000))
            tail = stream.read()
        failures = (
            b"RepoError:", b"OriginalAdmissionClosed:", b"OwnedCommandFailure:", b"error: could not compile",
            b"Complete compiler descriptor inventory required", b"no space left on device", b"ENOENT: no such file or directory, lstat",
        )
        lower_tail = tail.lower()
        if any(failure.lower() in lower_tail for failure in failures):
            raise SystemExit("Browser source-cut build stopped before serving XLSX")
        if time.time() - build.stat().st_mtime > 600:
            raise SystemExit("Browser source-cut build stopped reporting progress")
        time.sleep(5)
    print(f"XLSX playground serves HTML at {url}", flush=True)
    status = 0
    environment = os.environ.copy()
    environment["SEMIO_XLSX_TEST_RESULT_PREFIX"] = Path(args.result_prefix).name
    if args.wasm_default:
        environment.pop("SEMIO_XLSX_TEST_LOW_MEMORY", None)
    else:
        environment["SEMIO_XLSX_TEST_LOW_MEMORY"] = "1"
    for name, script, arguments in outcomes:
        log = generated / f"{Path(args.result_prefix).name}-{name}.log"
        with log.open("w") as stream:
            result = subprocess.run(
                ["repo", "capacity", "run", f"--memory={args.memory}", "--language=en", "--",
                 "repo", "tools", "exec", "--light", "bun", "--", str(ticket / script), *(url if value == "auto" else value for value in arguments)],
                env=environment,
                stdout=stream, stderr=subprocess.STDOUT,
            )
        print(f"{name} exit={result.returncode}", flush=True)
        status = status or result.returncode
        if result.returncode:
            with log.open("rb") as stream:
                stream.seek(max(0, log.stat().st_size - 65536))
                if b"Shell not ready" in stream.read():
                    print("XLSX browser startup failed. The remaining journeys are pending.", flush=True)
                    break
    return status


if __name__ == "__main__":
    raise SystemExit(main())
