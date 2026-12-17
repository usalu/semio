"""🧪 Exercise actual Shell typed-download delivery against controlled host and actor ports."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
name, digest = sys.argv[1:]
assert Path(name).name == name
path = generated / name
assert sha256(path.read_bytes()).hexdigest() == digest
with ZipFile(path) as archive:
    manifest = json.loads(archive.read("stage.json"))
    def member(suffix):
        name, = [name for name in manifest["outputs"] if name.endswith(suffix)]
        payload = archive.read("tree/" + name)
        assert sha256(payload).hexdigest() == manifest["outputs"][name]
        return payload.decode()
    drain = member("/📤️SegmentedDownload/🟦️.ts").replace('"@semio-tech/framework/actor/shard-client"', '"./contract.ts"')
    wire = member("/🔌️PluginRuntime/🪟️retained-ui-patch/🟦️.ts")
    exports = member("/⚡️host-effects/📤️export-effects/🟦️.ts")
arm = wire[wire.index('    case "download-typed-operation":'):wire.index('    case "download-media-export":')]
wire = wire[wire.index("export function wireEffectToFriendly"):wire.index('  switch (effect.tag) {')]
wire = wire[:wire.index("  const params =")] + "  switch (effect.tag) {\n" + arm + "    default: return null;\n  }\n}\n"
handler = exports[exports.index("export async function applyDownloadTypedOperationEffect"):exports.index("/** 💾️ Delivers an inline")]
contract_path = Path("🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts")
with TemporaryDirectory(prefix="shell-download-", dir=generated) as scratch:
    root = Path(scratch)
    (root / "drain.ts").write_text(drain)
    (root / "contract.ts").write_bytes(contract_path.read_bytes())
    (root / "wire.ts").write_text("const wireHostEffect = (effect: WireVariant) => effect;\n" + wire)
    (root / "handler.ts").write_text('''import { drainTypedDownload, typedDownloadRetirementOwner } from "./drain.ts";
export let sinkFactory: () => Promise<{ write(bytes: Uint8Array): Promise<void>; close(): Promise<void>; abort(reason?: unknown): Promise<void> }>;
export function setSink(factory: typeof sinkFactory) { sinkFactory = factory; }
const shellSegmentedDownloadSinkFactory = () => sinkFactory();
''' + handler)
    (root / "route.test.ts").write_bytes((ticket / "typed-download-shell-boundary-dec13.test.ts").read_bytes())
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", "./route.test.ts"], cwd=root, check=True)
