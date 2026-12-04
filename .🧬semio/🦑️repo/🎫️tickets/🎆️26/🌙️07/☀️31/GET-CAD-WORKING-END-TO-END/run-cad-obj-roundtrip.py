
"""🧪 Run a CAD browser journey on the digest-verified native fallback."""

import sys
import argparse
import importlib.util
import json
import os
import re
from pathlib import Path
import signal
import socket
import subprocess
import time
import urllib.error
import urllib.request

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
SPEC = importlib.util.spec_from_file_location("cad_smoke", TICKET / "smoke-canonical-cad.py")
SMOKE = importlib.util.module_from_spec(SPEC)
sys.dont_write_bytecode = True
SPEC.loader.exec_module(SMOKE)


def acceptance_custody(code, process, same_reference, verify):
    if code:
        return code
    try:
        if process.poll() is not None or not same_reference():
            return 2
        result = verify()
        if result:
            return result
        return 0 if process.poll() is None and same_reference() else 2
    except (OSError, ValueError, subprocess.SubprocessError):
        return 2


def browser_deadline(journey):
    """⏱️ Fund the two-language reload journey from its bounded public phases."""
    if journey == "archive-edit-reload":
        return 2 * sum((60, 300, 240, 30, 30, 60, 300, 240, 120, 20, 120, 30, 30)) + 440
    return 900


def journey_contract(journey, private):
    """🧾 Name the exact journey and bilingual verdict, requiring private custody where needed."""
    contracts = {
        "obj-roundtrip": ("cad-obj-roundtrip-journey", "export OBJ and import it into a fresh document"),
        "archive-cancellation": ("cad-archive-cancellation-journey", "an admitted CAD document import cancels from Tasks and preserves the prior document"),
        "archive-edit-reload": ("cad-archive-edit-reload-journey", "an edited archive restores its exact document after page reload"),
        "acceptance": ("cad-journey", None),
    }
    if journey not in contracts or (journey in ("acceptance", "archive-edit-reload") and not private):
        raise ValueError("journey requires the selected private receipt")
    return contracts[journey]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("digest", help="SHA-256 of the known exported component")
    parser.add_argument("--label", help="Separate named evidence directory for this retry")
    parser.add_argument("--private-receipt", type=Path, help="Prepared private instance receipt")
    parser.add_argument("--journey", choices=("obj-roundtrip", "archive-cancellation", "archive-edit-reload", "acceptance"), default="obj-roundtrip")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-f0-9]{64}", args.digest):
        parser.error("digest must be a lowercase SHA-256")
    if args.label is not None and not re.fullmatch(r"[a-z0-9-]+", args.label):
        parser.error("--label must use lowercase letters, digits or hyphens")
    label = f"-{args.label}" if args.label is not None else ""
    try:
        launcher, step = journey_contract(args.journey, args.private_receipt is not None)
    except ValueError as error:
        parser.error(str(error))
    output = GENERATED / f"{args.journey}-{args.digest[:12]}{label}"
    output.mkdir(exist_ok=True)
    receipt = output / f"{launcher}.json"
    receipt.unlink(missing_ok=True)
    if args.journey == "acceptance":
        (output / "private-acceptance.json").unlink(missing_ok=True)

    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    url = f"http://127.0.0.1:{port}/"
    env = {
        **os.environ,
        "CAD_ACCEPTANCE_FROZEN": "1",
        "CAD_ARCHIVE_PROBE": "1",
        "CAD_ARCHIVE_DIAGNOSTICS": "1",
        "CAD_JOURNEY_OUTPUT": str(output),
        "CAD_URL": url,
        "S_OS_PORT": str(port),
        "SEMIO_LANGUAGE": "en",
    }
    transpiled = GENERATED / "native-stage/📐️cad/transpiled"
    if args.private_receipt is not None:
        private_path = args.private_receipt.resolve(strict=True)
        if private_path.name != "instance.json" or not private_path.parent.name.startswith("private-") or private_path.parent.parent != GENERATED.resolve():
            parser.error("private receipt must be in this ticket generated output")
        private = json.loads(private_path.read_text(encoding="utf-8"))
        settings = private.get("environment", {})
        if private.get("version") != 1 or private.get("digest") != args.digest or set(settings) != {"SEMIO_DEV_SERVE_INSTANCE_ROOT", "S_DATA_DIR", "SEMIO_VITE_CACHE_DIRECTORY"} or settings["SEMIO_DEV_SERVE_INSTANCE_ROOT"] != private.get("instanceRoot"):
            parser.error("private receipt does not match the selected CAD component")
        transpiled = Path(private["transpiled"]).resolve(strict=True)
        if not transpiled.is_relative_to(private_path.parent):
            parser.error("private transpiler output is outside its stage")
        env.update(settings)
    env.pop("CAD_HYDRATION_TRACE_CORE", None)
    group = {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if os.name == "nt" else {"start_new_session": True}
    bun = ["repo", "tools", "exec", "--light", "bun", "--"]
    serve_log = output / "serve.log"
    with serve_log.open("w") as log:
        process = subprocess.Popen(
            [*bun, str(TICKET / "serve-cad-native.ts")],
            cwd=SMOKE.ROOT, env=env, stdout=log, stderr=subprocess.STDOUT, **group,
        )
        try:
            deadline = time.monotonic() + 240
            while time.monotonic() < deadline:
                if process.poll() is not None:
                    raise RuntimeError(f"Native CAD host exited before readiness ({process.returncode})")
                if f"Cad dev host ready on {url}" in serve_log.read_text(errors="replace"):
                    try:
                        with urllib.request.urlopen(url, timeout=2) as response:
                            if response.status == 200:
                                break
                    except (TimeoutError, urllib.error.URLError):
                        pass
                time.sleep(2)
            else:
                raise TimeoutError("Native CAD host did not become ready")

            if args.journey in ("acceptance", "archive-edit-reload"):
                stage_before = private_path.read_bytes()
                reference_before = SMOKE.reference_custody([args.digest, str(transpiled)])
            with (output / "served-component.txt").open("w") as evidence:
                subprocess.run(
                    [*bun, str(TICKET / "verify-served-cad.ts"), url, args.digest, str(transpiled)],
                    cwd=SMOKE.ROOT, env=env, stdout=evidence, stderr=subprocess.STDOUT, check=True, timeout=240,
                )

            if args.journey == "acceptance":
                with (output / "journey.log").open("w") as report:
                    print(f"Private CAD acceptance fallback; digest {args.digest}; private receipt {private_path}", file=report, flush=True)
                    code = SMOKE.verify_browser(url, env, group, report, output)
                    def same_reference():
                        return private_path.read_bytes() == stage_before and SMOKE.reference_custody([args.digest, str(transpiled)]) == reference_before
                    def verify_served():
                        with (output / "served-component-after.txt").open("w") as post:
                            return subprocess.run([*bun, str(TICKET / "verify-served-cad.ts"), url, args.digest, str(transpiled)], cwd=SMOKE.ROOT, env=env, stdout=post, stderr=subprocess.STDOUT, timeout=240).returncode
                    code = acceptance_custody(code, process, same_reference, verify_served)
                    print(f"Private CAD post-browser custody exit {code}", file=report, flush=True)
                evidence = {"version": 1, "route": "private-native-cad-fallback", "digest": args.digest,
                            "privateInstanceReceipt": str(private_path), "journeyReceipt": receipt.name,
                            "status": "pass" if code == 0 else "fail", "exitCode": code}
                (output / "private-acceptance.json").write_text(json.dumps(evidence, indent=2) + "\n", encoding="utf-8")
                print(f"Private CAD acceptance fallback exit {code} in {output}")
                return code

            with (output / "journey.log").open("w") as report:
                browser = subprocess.Popen(
                    [*bun, str(TICKET / f"{launcher}.ts"), "en", "de"],
                    cwd=SMOKE.ROOT, env=env, stdout=report, stderr=subprocess.STDOUT, **group,
                )
                try:
                    code = browser.wait(timeout=browser_deadline(args.journey))
                finally:
                    SMOKE.stop(browser)
            if code != 0:
                return code
            rows = json.loads(receipt.read_text(encoding="utf-8"))
            expected = {f"{lang}: {step}" for lang in ("en", "de")}
            passed = {row["step"] for row in rows if row["pass"] is True}
            print(f"Native CAD {args.journey} {len(passed)}/{len(expected)} in {output}")
            code = 0 if len(rows) == len(expected) and passed == expected else 2
            if args.journey == "archive-edit-reload":
                def same_reference():
                    return private_path.read_bytes() == stage_before and SMOKE.reference_custody([args.digest, str(transpiled)]) == reference_before
                def verify_served():
                    with (output / "served-component-after.txt").open("w") as post:
                        return subprocess.run([*bun, str(TICKET / "verify-served-cad.ts"), url, args.digest, str(transpiled)], cwd=SMOKE.ROOT, env=env, stdout=post, stderr=subprocess.STDOUT, timeout=240).returncode
                code = acceptance_custody(code, process, same_reference, verify_served)
            return code
        finally:
            SMOKE.stop(process)


def terminate(_signum, _frame):
    raise KeyboardInterrupt


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, terminate)
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        raise SystemExit(130)
