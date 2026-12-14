"""Install the macOS worker's independent sleep guard."""

import platform
from pathlib import Path
import runpy


LABEL = "tech.semio.worker.keep-awake"


def configuration():
    return {
        "Label": LABEL,
        "ProgramArguments": ["/usr/bin/caffeinate", "-is"],
        "RunAtLoad": True,
        "KeepAlive": True,
        "ProcessType": "Background",
    }


if __name__ == "__main__":
    if platform.system() != "Darwin":
        raise SystemExit("The macOS sleep guard requires launchd")
    installer = runpy.run_path(str(Path(__file__).with_name("install-release-agent.py")))
    print(installer["install_job"](Path.home(), configuration()))
