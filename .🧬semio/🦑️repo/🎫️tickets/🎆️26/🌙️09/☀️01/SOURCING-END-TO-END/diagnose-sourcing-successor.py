"""🛰️ Run the cumulative Sourcing ingress reproduction when its managed successor is ready."""

import os
from pathlib import Path
import subprocess
import sys
import time
from urllib.request import urlopen


def main(url, process_id, output):
    owner = Path(__file__).parent
    while True:
        try:
            os.kill(process_id, 0)
        except ProcessLookupError:
            raise SystemExit("Managed Sourcing launch exited before the diagnostic browser started.")
        try:
            with urlopen(url, timeout=3) as response:
                if response.status == 200:
                    break
        except OSError:
            pass
        time.sleep(3)
    print(f"Managed Sourcing responded on {url}; submitting the cumulative editing diagnostic.", flush=True)
    env = dict(os.environ, SOURCING_URL=url, JOURNEY="editing", JOURNEY_ARTIFACTS=output,
               SEMIO_RUNTIME_DIAGNOSTICS="1",
               STEPS=r"^selection: (a row click|Set Selection Mode|Select All shortcut|Set Granularity|shift range|the Pool selection|a Curated row click)|^hover:")
    return subprocess.call(["repo", "capacity", "run", "--memory=768", "--cpu=2", "--",
                            "repo", "tools", "exec", "--light", "bun", "--",
                            str(owner / "journey-editing.ts"), "en"], env=env)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1], int(sys.argv[2]), sys.argv[3]))
