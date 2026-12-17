"""🧪 Resolve the staged actor WIT and inspect generated exact-download declarations."""
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
stage = generated / "wgpu-typed-download-batch-native-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest() == "1cb9e975038d439ce936c568c06711bff25738dd2be35664d5a96b16bdf1f58d"
schema = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema")
with TemporaryDirectory(prefix="typed-wit-", dir=generated) as scratch, ZipFile(stage) as archive:
    manifest = json.loads(archive.read("stage.json"))
    directory = Path(scratch)
    witness = directory / "wit"
    witness.mkdir()
    for path in sorted(schema.glob("*.wit")):
        name = path.as_posix()
        if name in manifest["outputs"]:
            content = archive.read("tree/" + name)
            assert sha256(content).hexdigest() == manifest["outputs"][name]
        else:
            content = path.read_bytes()
        (witness / path.name).write_bytes(content)
    if "--rust" in sys.argv:
        dependencies = Path.cwd() / ".cache/b/r/m/u/l/p43afb/debug/build"
        bindgen, = (dependencies / "wit-bindgen").glob("*/out/*.rmeta")
        cached = (generated / "draw-worker-real.rsp").read_text().splitlines()
        search = [argument for i, line in enumerate(cached[:-1]) if line == "-L" for argument in ("-L", cached[i + 1])]
        test = directory / "declare.rs"
        test.write_text("""#![allow(unsafe_op_in_unsafe_fn)]
use wit_bindgen::generate;
generate!({
    world: "actor",
    path: "WIT",
    async: [
        "-import:semio:framework/pure@1.0.0#operation-begin",
        "-import:semio:framework/pure@1.0.0#operation-progress",
        "-import:semio:framework/pure@1.0.0#operation-allocation",
        "-import:semio:framework/pure@1.0.0#operation-reserve-return",
        "-import:semio:framework/pure@1.0.0#operation-finish",
    ],
    generate_unused_types: true,
    disable_custom_section_link_helpers: true,
});
use exports::semio::framework::jobs::{Guest, TypedDownloadRead, TypedDownloadReadCall, TypedDownloadRetireCall};
use semio::framework::effects::TypedOperationResultToken;

pub fn page_boundaries(result: TypedDownloadRead) -> Option<Vec<Vec<u8>>> {
    match result { TypedDownloadRead::Chunks(pages) => Some(pages), _ => None }
}

pub async fn actual_generated_methods<T: Guest>(origin: TypedOperationResultToken) -> (TypedDownloadReadCall, TypedDownloadRetireCall) {
    (T::read_typed_download(origin).await, T::retire_typed_download(origin).await)
}
""".replace("path: \"WIT\"", "path: " + json.dumps(str(witness), ensure_ascii=False)))
        args = ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024",
                "--crate-type=lib", "--emit=metadata", "-o", str(directory / "declare.rmeta"),
                "--extern", f"wit_bindgen={bindgen}", "--extern", f"wit_bindgen={bindgen.with_suffix('.rlib')}",
                *search, str(test)]
        response = directory / "rustc.rsp"
        response.write_text("\n".join(args[6:]) + "\n")
        subprocess.run([*args[:6], "@" + str(response)], check=True,
                       env={**__import__("os").environ, "CARGO_MANIFEST_DIR": str(directory)})
        print("Rust generated Guest trait accepts both exact-token methods and result records.")
        raise SystemExit(0)
    output = directory / "types"
    subprocess.run(["repo", "tools", "exec", "--light", "jco", "--", "guest-types", str(witness),
                    "--world-name", "actor", "--async-mode", "jspi", "--out-dir", str(output)], check=True)
    jobs, = output.rglob("*jobs.d.ts")
    text = jobs.read_text()
    for function, outcome in (("readTypedDownload", "TypedDownloadReadCall"), ("retireTypedDownload", "TypedDownloadRetireCall")):
        assert re.search(rf"{function}\(origin: TypedOperationResultToken\).*{outcome}", text), text
    assert all(field in text for field in ("workUnitsSpent: bigint", "input: RetainedTurnInput", "spent: RetainedProgress"))
    assert re.search(r"tag: [\'\"]chunks[\'\"]", text), text
    assert "Uint8Array[]" in text or "Array<Uint8Array>" in text, text
    effects, = output.rglob("*effects.d.ts")
    token = effects.read_text().split("interface TypedOperationResultToken", 1)[1].split("}", 1)[0]
    assert all(field in token for field in ("receiver: number", "operation: bigint", "generation: bigint", "sequence: number", "attempt: number")), token
    print("Generated both funded guest calls with the complete original token and exact receipt fields.")
