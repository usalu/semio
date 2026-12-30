"""🧊️ Records a change to the frozen build copy in its hash list: new digest, time, reason, and whether the live file matches."""
import hashlib, sys, time
from pathlib import Path

COPY = Path("/private/tmp/claude-501/s/068211072079/scratchpad/f")
LIVE = Path("/Users/ueli/Documents/semio")
LIST = next(LIVE.glob(".🧬semio/🦑️repo/🎫️tickets/*26/*09/*05/BLOCK-PLUGIN-END-TO-END")) / "🗑️generated/frozen-source-sha256.txt"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else "absent"


def main(reason, names):
    with LIST.open("a") as file:
        for name in names:
            frozen, live = digest(COPY / name), digest(LIVE / name)
            line = f"# changed {time.strftime('%H:%M:%S')} {frozen}  {name}  reason: {reason}  live: {'same' if frozen == live else 'differs'}"
            file.write(line + "\n")
            print(line[:40], "live same" if frozen == live else "LIVE DIFFERS", name[-60:])


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
