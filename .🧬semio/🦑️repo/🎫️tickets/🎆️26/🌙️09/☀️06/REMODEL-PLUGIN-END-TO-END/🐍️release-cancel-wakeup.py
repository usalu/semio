"""🕰️ Apply the reviewed archive cancel wakeup to the pinned Pages renderer."""

from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
from subprocess import run
import sys


HOST = Path("🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts")
TRANSFER = Path("🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts")


def replace_once(text, before, after):
    if text.count(before) != 1:
        raise ValueError(f"Expected exactly one {before!r}")
    return text.replace(before, after)


def read_reviewed(path, digest):
    result = path.read_bytes()
    if sha256(result).hexdigest() != digest:
        raise ValueError(f"Pinned release input changed: {path}")
    return result.decode()


def plan(overlay):
    host_path, transfer_path = overlay / HOST, overlay / TRANSFER
    host = host_path.read_text()
    transfer = transfer_path.read_text()
    host_digest = sha256(host.encode()).hexdigest()
    transfer_digest = sha256(transfer.encode()).hexdigest()
    if (host_digest, transfer_digest) == ("07a526802aae4028bf9bacb7a5beae5793bce6b07405eff90fbc35c2fde2f832", "e146558603eb7074e1dad0edcac9ebacec8673645b7f02f6c8591d8083f54c9c"):
        return []
    host = read_reviewed(host_path, "005018d379f7d16e5a4d41190702e74272c8c16daaeedfed731f6d13a073e313")
    transfer = read_reviewed(transfer_path, "22cdec391065e506b2eec09e3e973c21e0167e67564fb31adb540ec6adb26f8e")
    live = read_reviewed(HOST, "f2e875d7bfcde3790f7a06b7e8904a645f344f27a5d852e2d59d3dc4db17f9ba")
    new_poll_start = live.index("export const archivePollPauseMsV1")
    new_poll = live[new_poll_start:live.index("//#endregion", new_poll_start)].rstrip()
    old_poll_start = host.index("/** ⏳️ Lets archive maintenance")
    old_poll = host[old_poll_start:host.index("//#endregion", old_poll_start)].rstrip()
    updated_host = replace_once(host, old_poll, new_poll)
    updated_host = replace_once(updated_host, "{ hostContinuations, unthrottledPause }", "{ hostContinuations, unthrottledPause, unthrottledTimeout }")
    updated_transfer = replace_once(transfer, "        if (signal?.aborted) host.requestCancel();", "        const cancelObserved = signal?.aborted === true;\n        if (cancelObserved) host.requestCancel();")
    updated_transfer = replace_once(updated_transfer, "await nextArchivePollTurnV1(advanced);", "await nextArchivePollTurnV1(advanced, signal, cancelObserved);")
    return [(overlay / HOST, updated_host), (overlay / TRANSFER, updated_transfer)]


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("overlay", type=Path)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--locked", action="store_true")
    args = parser.parse_args()
    if args.apply and not args.locked:
        scratch = Path(__file__).parent / "🗑️generated"
        lockf = "/usr/bin/lockf"
        run([lockf, "-t", "10", "-k", str(scratch / "remodel-turn.lock"), lockf, "-t", "10", "-k", str(scratch / "build.lock"), sys.executable, "-I", __file__, str(args.overlay), "--apply", "--locked"], check=True, timeout=30)
        return
    for path, data in plan(args.overlay):
        print(sha256(data.encode()).hexdigest(), path)
        if args.apply:
            path.write_bytes(data.encode())


if __name__ == "__main__":
    main()
