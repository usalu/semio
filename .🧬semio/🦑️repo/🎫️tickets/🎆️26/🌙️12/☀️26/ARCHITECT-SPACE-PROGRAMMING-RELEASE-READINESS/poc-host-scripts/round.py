"""🏛️ Compile and verify a local Architect proof from one retained source capture."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    args = parser.parse_args()
    capture = args.capture.resolve(strict=True)
    if not re.fullmatch(r"[a-f0-9]{12}", capture.name):
        parser.error("Use a retained capture directory named by its 12-character digest prefix.")
    scripts = Path(__file__).resolve().parent
    ticket = scripts.parent
    workspace = ticket.parents[6]
    environment = os.environ.copy()
    for inherited in ("SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_HOST_CAPACITY"):
        environment.pop(inherited, None)
    environment.update(
        SEMIO_OWNED_SOURCE_SNAPSHOT=str(capture),
        SEMIO_LANGUAGE="en",
        SEMIO_BUILD_MODE="prototype",
        SEMIO_OFFLOAD="auto",
        POC_SOURCE_CAPTURE=capture.name,
    )
    command = ["repo", "tools", "exec", "--light", "repo", "--", "dev", "browser-describe", "architect",
               f"--snapshot-root={capture}"]
    with subprocess.Popen(command, cwd=workspace, env=environment, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True, errors="replace") as process:
        receipt = None
        for line in process.stdout:
            print(line, end="", flush=True)
            match = re.match(r"^Run (\d{8}T\d{9}Z-\d+-[a-z0-9]+): output and log", line)
            if match and receipt is None:
                receipt = match[1]
        status = process.wait()
        if status:
            raise SystemExit(status)
    if receipt is None:
        raise RuntimeError("The managed compilation returned no receipt.")
    module = workspace / ".cache/b/p/m/browser/prototype/modules/🏛️architect"
    check = [sys.executable, str(ticket / "verify-held-architect-custody.py"), receipt, str(capture), str(module)]
    subprocess.run(check, cwd=workspace, check=True)
    name = f"site-{capture.name}-{receipt.rsplit('-', 1)[-1]}"
    site = ticket / "🗑️generated/poc-host" / name
    if site.exists() or site.is_symlink():
        raise FileExistsError(site)
    subprocess.run([str(scripts / "build.sh"), "architect", name, f"architect={module}"],
                   cwd=workspace, env=environment, check=True)
    subprocess.run([*check, "--site", str(site)], cwd=workspace, check=True)
    print(site)


if __name__ == "__main__":
    main()
