from pathlib import Path
from datetime import datetime
import os
import socket
import subprocess
import sys
import time

generated = Path(__file__).resolve().parent / "🗑️generated"
old_hub = "50779"
windows_replay = "66972"
observer = "74832"


def read_pid(name):
    return (generated / (name + ".pid")).read_text().strip()


def process_exists(pid):
    value = subprocess.run(["ps", "-p", pid, "-o", "pid="], capture_output=True,
                           text=True, timeout=5)
    if value.returncode not in (0, 1):
        raise RuntimeError(f"Unable to check owner {pid}")
    return value.stdout.strip() == pid


def wait_for_sourcing():
    if read_pid("sourcing-managed-component-pin-replay") != windows_replay:
        raise RuntimeError("Managed component replay identity changed")
    if read_pid("sourcing-resume-after-pin") != observer:
        raise RuntimeError("Sourcing acceptance observer identity changed")
    receipt = generated / "sourcing-resume-after-pin.exit"
    while process_exists(observer) and not receipt.is_file():
        time.sleep(5)
    if not receipt.is_file():
        raise RuntimeError("Sourcing acceptance observer exited without terminal evidence")
    status = int(receipt.read_text())
    replay_status = int((generated / "sourcing-managed-component-pin-replay.exit").read_text())
    if not status and replay_status:
        raise RuntimeError("Sourcing acceptance cannot succeed after a failed component replay")
    if not status and (generated / "functional-journeys-after-descriptor-publication" / "runner.exit").read_text().strip() != "0":
        raise RuntimeError("Successful acceptance requires the full journey receipt")
    print("Sourcing acceptance terminal status", status, flush=True)


def main():
    if read_pid("presence-live") != old_hub or process_exists(old_hub):
        raise RuntimeError("Old Hub supervisor has not drained")
    if (generated / "presence-live.exit").read_text().strip() != "143":
        raise RuntimeError("Old Hub supervisor did not record the controlled stop")
    wait_for_sourcing()
    with socket.socket() as test:
        test.settimeout(1)
        if test.connect_ex(("127.0.0.1", 8789)) == 0:
            raise RuntimeError("The Hub listen port is already owned")
    archive = datetime.now().astimezone().strftime("%Y-%m-%d-%H%M") + "-after-sourcing"
    env = dict(os.environ, S_PRESENCE_HUB_MEMORY_MB="4096")
    subprocess.run([sys.executable, str(generated / "restart-failed-hub.py"), old_hub, archive],
                   env=env, stdin=subprocess.DEVNULL, check=True)


if __name__ == "__main__":
    with (generated / "hub-after-sourcing-acceptance.lock").open("x"):
        status = 1
        try:
            main()
            status = 0
        finally:
            with (generated / "hub-after-sourcing-acceptance.exit").open("x") as receipt:
                receipt.write(f"{status}\n")
