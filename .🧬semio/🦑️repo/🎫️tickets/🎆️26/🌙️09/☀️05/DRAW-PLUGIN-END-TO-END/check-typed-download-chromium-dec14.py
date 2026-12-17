"""🧪 Exercise the staged typed drain and coordinator anchor in Chromium."""

from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
name, checksum, *options = sys.argv[1:]
assert options in ([], ["--base64"], ["--base64", "--benchmark"])
assert Path(name).name == name and name.endswith(".zip")
source = generated / name
assert sha256(source.read_bytes()).hexdigest() == checksum
with ZipFile(source) as stage, ZipFile(generated / (name[:-4] + "-chromium-dependencies-peer.zip")) as peer:
    manifest = json.loads(stage.read("stage.json"))
    capture = json.loads(peer.read("manifest.json"))
    assert not capture["guardFailures"]

    def member(suffix):
        path, = [name for name in manifest["outputs"] if name.endswith(suffix)]
        value = stage.read("tree/" + path)
        assert sha256(value).hexdigest() == manifest["outputs"][path]
        return value

    drain = member("/📤️SegmentedDownload/🟦️.ts").replace(
        b'"@semio-tech/framework/actor/shard-client"', b'"./contract.ts"')
    contract = member("/🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts")
    [sink] = [path for path in capture["effective"] if path.endswith("/📥️downloads-and-file-requests/🟦️.ts")]
    digest = capture["effective"][sink]["sha256"]
    helper = peer.read("peer/" + digest)
    assert sha256(helper).hexdigest() == digest

lines = helper.decode().splitlines()
timeout, = [line for line in lines if line.startswith("export const DOWNLOAD_MEDIA_EXPORT_REVOKE_MS ")]
factory, = [line for line in lines if line.startswith("export const shellSegmentedDownloadSinkFactory:")]
helper = helper.decode()
start = helper.index("function downloadMediaExportBlob(")
end = helper.index("\n/** 🌊 The default shell sink", start)
pdf = generated / "performance-dec10/fresh-clean-pdf-full-png-en/png-raster.pdf"
pdf_hash = "1bca6c556a7adfbca1e77dd188c460dcece865bdfe1a9b3a88b0a49c42ec5c59"
assert sha256(pdf.read_bytes()).hexdigest() == pdf_hash
baseline = None
if "--benchmark" in options:
    original = generated / "wgpu-typed-download-final-abort-dec14.zip"
    assert sha256(original.read_bytes()).hexdigest() == "18ddbd5da23b39b9a3c9672b33c5fc00e73e5002f515ef95327322cf0acc083c"
    with ZipFile(original) as before:
        manifest = json.loads(before.read("stage.json"))
        path, = [name for name in manifest["outputs"] if name.endswith("/📤️SegmentedDownload/🟦️.ts")]
        baseline = before.read("tree/" + path)
        assert sha256(baseline).hexdigest() == manifest["outputs"][path]
        baseline = baseline.replace(b'"@semio-tech/framework/actor/shard-client"', b'"./contract.ts"')

environment = dict(os.environ)
if "DRAW_ORACLE_CHROMIUM" not in environment:
    macos_chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    chromium = shutil.which("chromium") or shutil.which("google-chrome")
    if chromium or macos_chrome.is_file():
        environment["DRAW_ORACLE_CHROMIUM"] = chromium or str(macos_chrome)

with TemporaryDirectory(prefix="typed-chromium-", dir=generated) as scratch:
    root = Path(scratch)
    (root / "contract.ts").write_bytes(contract)
    (root / "download.ts").write_bytes(drain)
    (root / "shell.ts").write_text(
        'import { segmentedDownloadSinkFactory, type SegmentedDownloadSinkFactory } from "./download.ts";\n'
        + timeout + "\n" + helper[start:end] + "\n" + factory + "\n")
    entry = (
        'import { drainTypedDownload, TypedDownloadRetirementOwner } from "./download.ts";\n'
        'import { SEGMENTED_DOWNLOAD_CONTRACT } from "./contract.ts";\n'
        'import { shellSegmentedDownloadSinkFactory } from "./shell.ts";\n'
        'Object.assign(globalThis, { drawDownloadFixture: { drainTypedDownload, TypedDownloadRetirementOwner, '
        'SEGMENTED_DOWNLOAD_CONTRACT, shellSegmentedDownloadSinkFactory } });\n')
    if baseline is not None:
        (root / "baseline.ts").write_bytes(baseline)
        entry += (
            'import { drainTypedDownload as baselineDrain, TypedDownloadRetirementOwner as BaselineOwner } from "./baseline.ts";\n'
            'Object.assign(globalThis.drawDownloadFixture, { baselineDrain, BaselineOwner });\n')
    (root / "entry.ts").write_text(entry)
    subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--",
         str(ticket / "check-typed-download-chromium-dec14.mjs"), scratch, str(pdf), pdf_hash,
         "base64" if options else "identity"],
        cwd=root, env=environment, check=True,
    )
