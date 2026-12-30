"""🔌️ Wires the native Rust test-file route into the existing files: exact replacements, each applied once, safe to run again. It goes in after the native-execution slices, which already hold the grant edits and fill `shape`."""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve()
while not (ROOT / "🧰️framework").is_dir():
    ROOT = ROOT.parent
MODULES = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
BUILD = MODULES / "📚️library/🏗️build"
GRANT = BUILD / "🗂️queries/direct_grant.rs"
PHASES = BUILD / "🔬️test-file/🏃️run/🦀️cargo-phases/🦀️.rs"
COUNTS = BUILD / "🔬️test-file/🏃️run/🦀️cargo-phases/counts.rs"

EDITS = [
    (GRANT, "pub(super) struct Ask<'a> {", "pub(in crate::repo_cli) struct Ask<'a> {"),
    (GRANT, "    pub learned: Option<String>,\n}", "    pub learned: Option<String>,\n    pub shape: Option<&'a Shape<'a>>,\n}\n\n/// 📐️ Sizes the request of a run whose operation is not a directly started task: identifier, priority and learned peak in.\npub(in crate::repo_cli) type Shape<'a> = dyn Fn(&GatePolicy, &str, Option<&std::ffi::OsStr>, Option<u64>) -> io::Result<Prepared> + 'a;"),
    (GRANT, "pub(super) type Prepare<'a> =", "pub(in crate::repo_cli) type Prepare<'a> ="),
    (GRANT, "pub(super) fn held(", "pub(in crate::repo_cli) fn held("),
    (GRANT, "    let mut prepared = prepared(&gate, ask.workers, &identifier(), ask.cwd, ask.words, ask.jobs, priority.as_deref(), peak)?;",
        "    let id = identifier();\n    let mut prepared = match ask.shape {\n        Some(shape) => shape(&gate, &id, priority.as_deref(), peak)?,\n        None => prepared(&gate, ask.workers, &id, ask.cwd, ask.words, ask.jobs, priority.as_deref(), peak)?,\n    };"),
    (GRANT, "            Err(error) => break Err(Err(failed(format!(\"{error:?}\")))),",
        "            Err(admission::Error::Deadline) => break Err(Err(io::ErrorKind::TimedOut.into())),\n            Err(error) => break Err(Err(failed(format!(\"{error:?}\")))),"),
    (BUILD / "🗂️queries/current_plan.rs", "mod direct_grant;", "pub(in crate::repo_cli) mod direct_grant;"),
    (PHASES, "struct Phases {", "/// ⏱️ The preparation and execution windows of one Cargo test run and what its harness counted.\npub struct Phases {"),
    (PHASES, "    fn new(preparation: Duration, execution: Duration)", "    pub fn new(preparation: Duration, execution: Duration)"),
    (PHASES, "    fn write(&mut self, elapsed: Duration, bytes: &[u8]) {", "    pub fn write(&mut self, elapsed: Duration, bytes: &[u8]) {"),
    (PHASES, "    fn check(&mut self, elapsed: Duration) -> bool {", "    pub fn check(&mut self, elapsed: Duration) -> bool {"),
    (PHASES, "    fn finish(&mut self, elapsed: Duration, status: i32) -> i32 {",
        "    /// 📬️ Passed and failed tests of the harness lines seen, `None` when none was seen.\n    pub fn counts(&self) -> Option<(u64, u64)> {\n        self.verdict().counts.map(|counts| counts.totals())\n    }\n\n    pub fn finish(&mut self, elapsed: Duration, status: i32) -> i32 {"),
    (COUNTS, "impl Counts {\n", "impl Counts {\n    pub(super) fn totals(&self) -> (u64, u64) { (self.pass, self.fail) }\n\n"),
    (BUILD / "🔬️test-file/🧬️schema/🔣️.json", "\"failuresOmitted\": {", "\"changedSources\": {\"description\": \"Compiled sources that changed during a native run on the live tree; a passing row that names any is not a proof.\", \"type\": \"array\", \"items\": {\"type\": \"string\"}, \"minItems\": 1},\n        \"failuresOmitted\": {"),
    (MODULES / "⌨️cli/🧭️repo-cli/🦀️.rs", "mod test_file_plan {", "#[path = \"../../📚️library/🏗️build/🔬️test-file/🏃️native/🦀️.rs\"]\nmod test_file_native;\n\nmod test_file_plan {"),
    (BUILD / "⚙️operations/🔣️catalog.json", "\"nativeHandlers\": [\"test_file_plan::try_run\"],", "\"nativeHandlers\": [\"test_file_plan::try_run\", \"test_file_native::try_run\"],"),
    (BUILD / "⚙️operations/🗜️runtime/🔣️.json", '"nativeHandlers":["test_file_plan::try_run"]', '"nativeHandlers":["test_file_plan::try_run","test_file_native::try_run"]'),
]

TESTS = BUILD / "🗂️queries/🧪️tests/direct-grant.rs"


def main() -> int:
    texts = {path: path.read_text(encoding="utf-8") for path in {edit[0] for edit in EDITS} | {TESTS}}
    missing = []
    for path, old, new in EDITS:
        if new in texts[path]:
            continue
        if texts[path].count(old) != 1:
            missing.append(f"{path.relative_to(ROOT)}: {old!r} found {texts[path].count(old)} times")
            continue
        texts[path] = texts[path].replace(old, new)
    if "shape: None" not in texts[TESTS]:
        if texts[TESTS].count("let ask = Ask { policy,") != 1:
            missing.append("direct-grant test: Ask literal not found once")
        else:
            texts[TESTS] = texts[TESTS].replace("let ask = Ask { policy,", "let ask = Ask { shape: None, policy,")
    if missing:
        print("\n".join(missing), file=sys.stderr)
        return 1
    if "--check" not in sys.argv:
        for path, text in texts.items():
            if path.read_text(encoding="utf-8") != text:
                path.write_text(text, encoding="utf-8")
    print("wired" if "--check" not in sys.argv else "applicable")
    return 0


if __name__ == "__main__":
    sys.exit(main())
