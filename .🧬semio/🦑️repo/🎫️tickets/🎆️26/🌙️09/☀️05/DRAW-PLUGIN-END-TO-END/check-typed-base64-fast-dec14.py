"""🧪 Exercise both archived drains against Python's independent base64 encoder."""
from pathlib import Path
from zipfile import ZipFile
import base64
import json
import subprocess
from tempfile import TemporaryDirectory

ticket = Path(__file__).parent
with ZipFile(ticket / "🗑️generated/wgpu-typed-download-base64-text-dec14.zip") as archive, TemporaryDirectory(prefix="base64-fast-", dir=ticket / "🗑️generated") as folder:
    folder = Path(folder)
    renderer, = [name for name in archive.namelist() if name.endswith("/📤️SegmentedDownload/🟦️.ts")]
    contract, = [name for name in archive.namelist() if "🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts" in name]
    text = archive.read(renderer).decode().replace('"@semio-tech/framework/actor/shard-client"', '"./contract.ts"')
    (folder / "renderer.ts").write_text(text)
    (folder / "contract.ts").write_bytes(archive.read(contract))
    (folder / "test.test.ts").write_bytes((ticket / "typed-base64-fast-dec14.test.ts").read_bytes())
    values = [bytes((i * 73 + 19) % 256 for i in range(size)) for size in (1, 2, 3, 4, 17, 127, 1025, 3072)]
    (folder / "oracle.json").write_text(json.dumps([{"encoded": base64.b64encode(value).decode(), "hex": value.hex()} for value in values]))
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", "./test.test.ts"], cwd=folder, check=True)
