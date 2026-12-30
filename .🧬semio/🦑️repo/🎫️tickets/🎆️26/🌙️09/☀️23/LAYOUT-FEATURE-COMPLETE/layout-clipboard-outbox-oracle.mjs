/** 🪪️ Compiles the actual outbox stamping function and checks its neutral operation tokens. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";

const native = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit";
const publication = readFileSync(native + "/🦀️.rs", "utf8");
const first = publication.indexOf("fn stamp_clipboard_source(");
const last = publication.indexOf("enum OriginalPublicationAdvanceFailure", first);
const fixture = JSON.parse(readFileSync(native + "/🧪️tests/clipboard-source.json", "utf8"));
assert.ok(first >= 0 && last > first);
const validateU64String = new Ajv().compile({ type: "string", pattern: "^[1-9][0-9]{0,19}$" });
for (const token of [fixture.operation, fixture.generation, fixture.activation]) {
  assert.ok(validateU64String(token) && BigInt(token) <= 18_446_744_073_709_551_615n);
}
const temp = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(temp, { recursive: true });
const out = mkdtempSync(join(temp, "clipboard-origin-"));
try {
  const file = join(out, "stamp.rs");
  const bin = join(out, process.platform === "win32" ? "stamp.exe" : "stamp");
  writeFileSync(file, `
mod semio_framework { pub mod kernel {
    pub struct HostEffectOrigin { pub receiver: u32, pub operation: String, pub generation: String, pub sequence: u32, pub attempt: u8 }
    pub struct MountedUiActionOrigin { pub activation_generation: u64 }
    pub struct ClipboardSourceOrigin { pub operation: HostEffectOrigin, pub activation_generation: u64 }
} }
enum Effect {
    ClipboardWriteFromOperation { fragment: &'static str, source: &'static str, origin: Option<semio_framework::kernel::ClipboardSourceOrigin> },
    Plain,
}
${publication.slice(first,last)}
fn main() {
    use semio_framework::kernel::*;
    let emitted = || HostEffectOrigin { receiver: 7, operation: "${fixture.operation}".into(), generation: "${fixture.generation}".into(), sequence: 3, attempt: 1 };
    for mounted in [${fixture.cases.map(row => String(row.mounted)).join(", ")}] {
        let input = Effect::ClipboardWriteFromOperation {
            fragment: "text", source: "picture", origin: Some(ClipboardSourceOrigin {
                operation: HostEffectOrigin { receiver: 99, operation: "1".into(), generation: "2".into(), sequence: 6, attempt: 7 },
                activation_generation: 19,
            }),
        };
        let effect = stamp_clipboard_source(input, mounted.then_some(MountedUiActionOrigin { activation_generation: ${fixture.activation} }), emitted);
        let Effect::ClipboardWriteFromOperation { fragment, source, origin } = effect else { panic!("wrong effect") };
        assert_eq!((fragment, source), ("text", "picture"));
        if let Some(origin) = origin {
            let token = origin.operation;
            println!("{}:{}:{}:{}:{}:{}", token.receiver, token.operation, token.generation, token.sequence, token.attempt, origin.activation_generation);
        } else { println!("unmounted"); }
    }
    assert!(matches!(stamp_clipboard_source(Effect::Plain, None, || panic!("plain effect requested an origin")), Effect::Plain));
}
`);
  execFileSync("rustc", ["--edition=2021", file, "-o", bin], { stdio: "inherit" });
  const result = execFileSync(bin, { encoding: "utf8" }).trim().split("\n");
  assert.deepEqual(result, fixture.cases.map(row => row.mounted ? `7:${fixture.operation}:${fixture.generation}:3:1:${fixture.activation}` : "unmounted"));
  console.log(`${result.length} exact outbox provenance cases passed`);
} finally { rmSync(out, { recursive: true, force: true }); }
