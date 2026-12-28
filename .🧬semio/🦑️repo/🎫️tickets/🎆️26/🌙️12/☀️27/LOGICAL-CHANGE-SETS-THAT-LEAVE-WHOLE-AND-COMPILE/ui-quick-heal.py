"""🩹️ The fast way for 'could not resolve': the main session's `find-sender.py` names the machine whose importer equals live's and that has the missing file, its `heal-bundle.py` then fetches every missing file from that machine, create-only, until the interface bundles. Reads the output of `shell-start-check.ts` from stdin.

Exit 0: bundles again, 5: no such machine, several with different bytes, a damaged answer or still broken; then `ui-gap-fetch.py`, which asks every machine, decides."""
import os
import re
import subprocess
import sys

TOOLS = "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/"


def main():
    os.chdir("/Users/ueli/Documents/semio")
    found = re.search(r'Could not resolve: "(\.[^"]+)" <- (\S.*)', sys.stdin.read())
    if not found or not os.path.exists(found[2].strip()):
        print("no missing relative import")
        return 5
    importer = found[2].strip()
    missing = os.path.normpath(os.path.join(os.path.dirname(importer), found[1]))
    if os.path.exists(missing):
        print("it arrived by itself")
        return 0
    answer = subprocess.run(["python3", "-I", TOOLS + "find-sender.py", importer, missing], capture_output=True, text=True, timeout=600).stdout
    print(answer.strip())
    have = re.findall(r"^(g1-m\d\d) (importer = live|other importer) \| HAS IT ([0-9a-f]{8})", answer, re.M)
    senders = [machine for machine, state, _ in have if state == "importer = live"]
    if not senders or len({sha for _, _, sha in have}) != 1:
        print("no single version from the sender of the importer")
        return 5
    healed = subprocess.run(["python3", "-I", TOOLS + "heal-bundle.py", senders[0]], capture_output=True, text=True, timeout=1200)
    print((healed.stdout + healed.stderr).strip()[-900:])
    return 0 if healed.returncode == 0 else 5


if __name__ == "__main__":
    sys.exit(main())
