"""🧪 Run pinned browser download source against independent Python bytes."""
from base64 import b64decode, b64encode
from hashlib import sha256
import json
import os
import shutil
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
source, repository_test, contract = json.loads((ticket / "draw-browser-download-ports-dec13.json").read_text())
capture = generated / "wgpu-mounted-draw-export-output-regression-dec13-browser-download-contract-dependencies-peer.zip"
candidate = generated / "wgpu-mounted-draw-export-browser-download-dec13.zip"
with ZipFile(capture) as peer:
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    def read_exact(path):
        checksum = guard["effective"][path]["sha256"]
        value = peer.read("peer/" + checksum)
        assert sha256(value).hexdigest() == checksum
        return value
    original = read_exact(source)
    contract_source = read_exact(contract)
baseline = original
if "--candidate" in sys.argv:
    with ZipFile(candidate) as stage:
        manifest = json.loads(stage.read("stage.json"))
        assert sha256(original).hexdigest() == manifest["bases"][source]
        original = stage.read("tree/" + source)
        assert sha256(original).hexdigest() == manifest["outputs"][source]
        saved_test = stage.read("tree/" + repository_test)
        assert sha256(saved_test).hexdigest() == manifest["outputs"][repository_test]
fixture = (ticket / "draw-browser-download-dec13.json").read_bytes()
for sample in json.loads(fixture)["valid"]:
    assert b64decode("".join(sample["pages"]), validate=True).hex() == sample["decodedHex"]
pdf = (generated / "performance-dec10/fresh-clean-pdf-full-png-en/png-raster.pdf").read_bytes()
checksum = sha256(pdf).hexdigest()
assert checksum == "1bca6c556a7adfbca1e77dd188c460dcece865bdfe1a9b3a88b0a49c42ec5c59"
with TemporaryDirectory(prefix="browser-download-", dir=generated) as scratch:
    root = Path(scratch)
    (root / "contract.ts").write_bytes(contract_source)
    (root / "download.ts").write_bytes(original.replace(b'"@semio-tech/framework/actor/shard-client"', b'"./contract.ts"'))
    (root / "case.json").write_bytes(fixture)
    (root / "browser-download.test.ts").write_bytes((ticket / "draw-browser-download-test-dec13.ts").read_bytes())
    wire = root / "pdf.b64"
    wire.write_bytes(b64encode(pdf))
    args = ["repo", "tools", "exec", "--light", "bun", "--", "test", "./browser-download.test.ts"]
    if "--repository-drain" in sys.argv:
        assert "--candidate" in sys.argv
        source_tests = saved_test.decode()
        import_first = source_tests.index("import {\n  createSegmentedDownloadSink,")
        import_last = source_tests.index(' from "../../../📤️SegmentedDownload/🟦️.ts";', import_first)
        body_first = source_tests.index("//#region 🧱️Fixtures")
        body_last = source_tests.index("//#endregion 🧵Drain", body_first)
        test_source = 'import { describe, expect, it } from "bun:test";\n' + source_tests[import_first:import_last]
        test_source += ' from "./download.ts";\n' + source_tests[body_first:body_last]
        (root / "repo-drain.test.ts").write_text(test_source)
        args.append("./repo-drain.test.ts")
    if "--performance-only" in sys.argv:
        args += ["--test-name-pattern", "reconstructs"]
    if "--chromium" in sys.argv:
        assert "--candidate" in sys.argv
        sink_path = json.loads((ticket / "draw-chromium-download-ports-dec13.json").read_text())[-1]
        browser_capture = generated / "wgpu-mounted-draw-export-browser-download-dec13-chromium-dependencies-peer.zip"
        with ZipFile(browser_capture) as peer:
            guard = json.loads(peer.read("manifest.json"))
            assert not guard["guardFailures"]
            digest = guard["effective"][sink_path]["sha256"]
            helper_data = peer.read("peer/" + digest)
            assert sha256(helper_data).hexdigest() == digest
        helper = helper_data.decode()
        timeout = next(line for line in helper.splitlines() if line.startswith("export const DOWNLOAD_MEDIA_EXPORT_REVOKE_MS "))
        start = helper.index("function downloadMediaExportBlob(")
        end = helper.index("\n/** 🌊 The default shell sink", start)
        factory = next(line for line in helper.splitlines() if line.startswith("export const shellSegmentedDownloadSinkFactory:"))
        (root / "shell.ts").write_text(
            'import { segmentedDownloadSinkFactory, type SegmentedDownloadSinkFactory } from "./download.ts";\n'
            + timeout + "\n" + helper[start:end] + "\n" + factory + "\n"
        )
        (root / "baseline.ts").write_bytes(baseline.replace(b'"@semio-tech/framework/actor/shard-client"', b'"./contract.ts"'))
        (root / "entry.ts").write_text(
            'import { drainSegmentedMediaExport as baselineDrain } from "./baseline.ts";\n'
            'import { drainSegmentedMediaExport, SEGMENTED_DOWNLOAD_CONTRACT } from "./download.ts";\n'
            'import { shellSegmentedDownloadSinkFactory } from "./shell.ts";\n'
            'Object.assign(globalThis, { drawDownloadFixture: { drainSegmentedMediaExport, baselineDrain, SEGMENTED_DOWNLOAD_CONTRACT, shellSegmentedDownloadSinkFactory } });\n'
        )
        args = ["repo", "tools", "exec", "--light", "bun", "--",
                str(ticket / "check-draw-browser-download-chromium-dec13.mjs"), str(root)]
    environment = {**os.environ, "DRAW_DOWNLOAD_WIRE": str(wire), "DRAW_DOWNLOAD_SHA": checksum}
    if "--chromium" in sys.argv and "DRAW_ORACLE_CHROMIUM" not in environment:
        macos_chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
        chromium = shutil.which("chromium") or shutil.which("google-chrome")
        chromium = chromium or (str(macos_chrome) if macos_chrome.is_file() else None)
        if chromium:
            environment["DRAW_ORACLE_CHROMIUM"] = chromium
    result = subprocess.run(args, cwd=root, env=environment)
    sys.exit(result.returncode)
