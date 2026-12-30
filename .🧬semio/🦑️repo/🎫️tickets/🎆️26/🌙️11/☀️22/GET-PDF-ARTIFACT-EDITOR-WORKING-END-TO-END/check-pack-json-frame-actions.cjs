const { spawnSync } = require("node:child_process");
const { readFileSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");

const location = process.argv[2];
if (!location) throw new Error("Provide the live pack JSON grammar cursor source");
const current = readFileSync(location, "utf8");
const fixture = JSON.parse(readFileSync(join(__dirname, "pack-json-frame-actions.json"), "utf8"));
const begin = current.indexOf("#[derive(Clone,Copy)]\nenum FrameAction");
const end = current.indexOf("\n#[doc(hidden)]\npub struct JsonStringScan", begin);
if (begin < 0 || end < 0) throw new Error("Live grammar transition anchors changed");
const action = current.slice(begin, end);
const normal = current.slice(current.indexOf("pub(super) fn advance<S:"), current.indexOf("fn admit_container_depth"));
if (!/if self\.pending\.is_some\(\)[\s\S]+if let Some\(lexeme\)[\s\S]+frame\.index\.advance[\s\S]+let Some\(byte\)=byte[\s\S]+match frame_action\(frame,byte\)/u.test(normal)) {
  throw new Error("Normal JSON cursor stages are missing or out of order");
}
const lines = [];
for (const state of fixture.states) {
  lines.push(`let frame = JsonFrame::<()> { object: ${state.object}, state: ${state.state}, marker: Default::default() };`);
  const expectations = Object.entries(state.bytes).map(([byte, expected]) => `${byte} => "${expected}",`);
  if (expectations.length) lines.push(`for byte in 0..=u8::MAX { assert_eq!(name(frame_action(&frame, byte)), match byte { ${expectations.join(" ")} _ => "${state.otherwise}" }); }`);
  else lines.push(`for byte in 0..=u8::MAX { assert_eq!(name(frame_action(&frame, byte)), "${state.otherwise}"); }`);
}
const harness = `trait JsonParsedValue {}
impl JsonParsedValue for () {}
struct JsonFrame<V> { object: bool, state: u8, marker: std::marker::PhantomData<V> }
${action}
fn name(value: Result<FrameAction, ()>) -> &'static str {
 match value { Ok(FrameAction::Close) => "Close", Ok(FrameAction::Colon) => "Colon", Ok(FrameAction::Comma) => "Comma", Ok(FrameAction::Key) => "Key", Ok(FrameAction::Value) => "Value", Err(()) => "Error" }
}
fn main() { ${lines.join("\n")} }
`;
const area = join(__dirname, "🗑️generated"), source = join(area, "json-frame-check.rs");
const binary = join(area, process.platform === "win32" ? "json-frame-check.exe" : "json-frame-check");
writeFileSync(source, harness);
const compile = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", source, "-o", binary], { stdio: "inherit" });
if (compile.status !== 0) process.exit(compile.status ?? 1);
const result = spawnSync(binary, [], { stdio: "inherit" });
if (result.status !== 0) process.exit(result.status ?? 1);
console.log("2048 transitions of the actual Rust frame action passed");
