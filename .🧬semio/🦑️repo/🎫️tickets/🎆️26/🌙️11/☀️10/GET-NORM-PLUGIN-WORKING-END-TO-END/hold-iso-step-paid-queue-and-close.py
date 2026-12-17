from hashlib import sha256
from io import BytesIO
from pathlib import Path
import json
import os
import re
import sys
import tarfile

root = Path.cwd()
names = ['✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🦀️.rs', '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🧪️tests/🦀️.rs', '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-output/🧪️tests/🔣️.json', '✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️box-publication/🦀️.rs', '✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️box-publication/🧪️tests/🦀️.rs', '✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️box-publication/🧪️tests/🔣️.json', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️producer/🦀️.rs', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️producer/🧪️tests/🦀️.rs', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🗃️slots/🦀️.rs']
paths = {name: root / name for name in sorted(names)}
assert all(path.is_file() and path.resolve() == path for path in paths.values())
members = {name: path.read_bytes() for name, path in paths.items()}
digests = {name: sha256(value).hexdigest() for name, value in members.items()}
archive = Path.home() / ".local/share/semio/source-recovery/norm-iso-step-paid-queue-and-close-2026-12-13-0115.tgz"
with archive.open("xb") as stream:
    os.fchmod(stream.fileno(), 0o600)
    with tarfile.open(fileobj=stream, mode="w:gz") as packed:
        for name, value in (*members.items(), ("sha256.json", json.dumps(digests, ensure_ascii=False).encode())):
            entry = tarfile.TarInfo(name)
            entry.mode = 0o600
            entry.size = len(value)
            packed.addfile(entry, BytesIO(value))
with tarfile.open(archive, mode="r:gz") as packed:
    assert json.load(packed.extractfile("sha256.json")) == digests
    assert all(sha256(packed.extractfile(name).read()).hexdigest() == digest for name, digest in digests.items())
changed = [name for name, path in paths.items() if sha256(path.read_bytes()).hexdigest() != digests[name]]
assert not changed, changed
print("Verified", len(members), "source paths", archive.name, sha256(archive.read_bytes()).hexdigest())
