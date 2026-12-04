"""🧭 Build a separate source cut and admit the complete History-reference browser gate."""
import argparse
import os
from pathlib import Path
import re
import signal
import subprocess
from threading import Event, Thread
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
WAIT_SECONDS = 28800


def wait_for_file(path, cancellation, process=None):
    deadline = time.monotonic() + WAIT_SECONDS
    while time.monotonic() < deadline:
        if path.is_file() and path.stat().st_size:
            return True
        if process is not None and process.poll() is not None:
            raise RuntimeError(f"Owner exited {process.returncode} before writing {path.name}")
        if cancellation.wait(5):
            return False
    raise TimeoutError(f"Missing retained receipt {path.name}")


def release_source(source, holder):
    """🧹 Release a sealed source or cancel its pending admission."""
    source.with_suffix(".STOP").touch()
    if not source.with_suffix(".json").is_file() and holder.poll() is None:
        holder.terminate()
    try:
        holder.wait(timeout=45)
    except subprocess.TimeoutExpired:
        holder.terminate()
        try:
            holder.wait(timeout=10)
        except subprocess.TimeoutExpired:
            holder.kill()
            holder.wait()


def cancel(_signal, _frame):
    raise KeyboardInterrupt


def run_stage(command, **options):
    windows = os.name == "nt"
    with subprocess.Popen(command, start_new_session=not windows,
                          creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if windows else 0,
                          **options) as process:
        try:
            code = process.wait()
        except KeyboardInterrupt:
            if windows:
                process.send_signal(signal.CTRL_BREAK_EVENT)
                try:
                    process.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"],
                                   check=False, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            else:
                try:
                    os.killpg(process.pid, signal.SIGTERM)
                    deadline = time.monotonic() + 8
                    while time.monotonic() < deadline:
                        process.poll()
                        os.killpg(process.pid, 0)
                        time.sleep(0.05)
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            raise
        if code:
            raise subprocess.CalledProcessError(code, command)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("previous")
    parser.add_argument("supplemental")
    parser.add_argument("tag")
    parser.add_argument("--history-capability", action="store_true")
    args = parser.parse_args()
    if (not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,32}", args.tag)
            or not all(re.fullmatch(r"[a-z0-9][a-z0-9-]{0,60}", item) for item in (args.previous, args.supplemental))):
        parser.error("Use portable lowercase run tags")
    signal.signal(signal.SIGTERM, cancel)
    tag = args.tag
    with (GENERATED / f"{tag}-controller.claim").open("x", encoding="utf-8") as claim:
        claim.write(f"{os.getpid()}\n")
    cancellation = Event()
    phase, result = "previous-group", 1
    try:
        wait_for_file(GENERATED / f"{args.previous}-controller.status", cancellation)
        phase = "source"
        bun = subprocess.check_output(["repo", "tools", "exec", "--light", "bun", "--", "-p", "process.execPath"],
                                      cwd=ROOT, text=True).strip()
        starter = [bun, str(TICKET / "hold-acceptance-source.ts"), tag]
        source = GENERATED / f"acceptance-source-{tag}"
        permission = GENERATED / f"{tag}-previous-preview.status"
        env = os.environ | {"SEMIO_LANGUAGE": "en", "V": tag, "BUN_BINARY": bun, "HUB_CPU": "1",
                            "HUB_MEMORY": "4096", "ROBOTIC_HUB_MEMORY": "2560", "HUB_ATTEMPTS": "1",
                            "PUBLISH_ONLY": "1", "PROCESS_ACCEPTANCE_SOURCE_TAG": tag,
                            "PROCESS_ACCEPTANCE_REUSE_LANE": "1", "PROCESS_ACCEPTANCE_OWN_CAPACITY": "1",
                            "PUBLISH_AFTER_PREVIEW_STOP": str(permission),
                            "PUBLICATION_WAIT_SECONDS": str(WAIT_SECONDS)}
        with (GENERATED / f"{tag}-source.log").open("xb") as source_log, subprocess.Popen(
            starter, cwd=ROOT, env=env, stdout=source_log, stderr=subprocess.STDOUT
        ) as holder:
            try:
                wait_for_file(source.with_suffix(".json"), cancellation, holder)

                def release_publication():
                    receipt = GENERATED / f"{args.supplemental}-controller.status"
                    if wait_for_file(receipt, cancellation):
                        permission.write_text("preview stopped\n", encoding="utf-8")

                monitor = Thread(target=release_publication, daemon=True)
                monitor.start()
                phase = "candidate"
                with (GENERATED / f"{tag}-controller.log").open("xb") as log:
                    run_stage(["/bin/zsh", str(TICKET / "rebuild-process-acceptance.sh")],
                              cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
                if (GENERATED / f"{tag}.status").read_text(encoding="utf-8").strip() != "published status=0":
                    raise RuntimeError("The History-reference source cut did not publish both components")
                phase = "grouped-firefox"
                env |= {name: (GENERATED / f"{tag}-{component}-identity.value").read_text(encoding="utf-8").strip()
                        for name, component in (("EXPECTED_PROCESS_IDENTITY", "process"), ("EXPECTED_ROBOTIC_IDENTITY", "robotic"))}
                env |= {"V": f"{tag}-browser", "BROWSER_RETRY_PREVIEW": "1"}
                with (GENERATED / f"{tag}-controller-browser.log").open("xb") as log:
                    browser_flags = ["--history-reference"]
                    if args.history_capability:
                        browser_flags.append("--history-capability")
                    run_stage(["/bin/zsh", str(TICKET / "run-grouped-browser-acceptance.sh"), *browser_flags],
                              cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
                phase, result = "complete", 0
            finally:
                cancellation.set()
                release_source(source, holder)
    finally:
        (GENERATED / f"{tag}-controller.status").write_text(f"{phase} status={result}\n", encoding="utf-8")


if __name__ == "__main__":
    main()
