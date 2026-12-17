const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");

const session = path.resolve(process.argv[2]);
const rustc = fs.realpathSync(process.argv[3]);
const rows = JSON.parse(fs.readFileSync(path.join(session, "🧪️tests", "lock-preparation.json"), "utf8"));
const ajv = new Ajv({ strict: true });
const has = values => ajv.compile({ type: "array", contains: { enum: values } });
const explicit = has(["--locked", "--frozen"]);
const childOffline = has(["--offline", "--frozen"]);
for (const row of rows) {
  const [head] = row.words.join("\n").split(/(?:^|\n)--(?:\n|$)/, 1);
  const flags = head.split("\n");
  assert.equal(!explicit(flags), row.refresh, row.name);
  assert.equal(row.barred || childOffline(flags), row.registry, row.name);
}

const hooks = fs.readFileSync(path.join(session, "🪝️hooks", "🦀️.rs"), "utf8");
const start = hooks.indexOf("fn lock_preparation(");
const end = hooks.indexOf("fn ensure_mutable_lock(", start);
assert(start >= 0 && end > start);
const calls = rows.map(row =>
  `check(${JSON.stringify(row.name)}, &${JSON.stringify(row.words)}, ${row.barred}, ${row.refresh}, ${row.registry});`
).join("\n");
const harness = `
use std::{cell::RefCell, path::Path};

struct Context<'a> {
    words: &'a [String],
    calls: RefCell<Vec<&'static str>>,
    fail_refresh: bool,
}

${hooks.slice(start, end)}

fn ensure_mutable_lock(context: &Context<'_>, _: &Path, barred: bool) -> Result<(), i32> {
    context.calls.borrow_mut().push(if barred { "refresh-offline" } else { "refresh-online" });
    if context.fail_refresh { Err(130) } else { Ok(()) }
}

fn ensure_registry(context: &Context<'_>, _: &Path) -> Result<(), i32> {
    context.calls.borrow_mut().push("registry");
    Ok(())
}

fn check(name: &str, values: &[&str], barred: bool, refresh: bool, registry: bool) {
    let words: Vec<String> = values.iter().map(|value| (*value).to_owned()).collect();
    std::env::set_var("CARGO_NET_OFFLINE", if barred { "true" } else { "false" });
    let context = Context { words: &words, calls: RefCell::default(), fail_refresh: false };
    assert_eq!(ensure_lock(&context, Path::new(".")), Ok(()), "{name}");
    let mut expected = Vec::new();
    if refresh { expected.push(if barred { "refresh-offline" } else { "refresh-online" }); }
    if registry { expected.push("registry"); }
    assert_eq!(*context.calls.borrow(), expected, "{name}");
    if refresh && registry {
        let context = Context { words: &words, calls: RefCell::default(), fail_refresh: true };
        assert_eq!(ensure_lock(&context, Path::new(".")), Err(130), "{name}");
        assert_eq!(*context.calls.borrow(), &expected[..1], "{name}");
    }
}

#[test]
fn observes_the_exact_native_lock_dispatch() {
    ${calls}
}
`;
const scratch = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "cargo-lock-proof-"));
try {
  const source = path.join(scratch, "proof.rs");
  const binary = path.join(scratch, process.platform === "win32" ? "proof.exe" : "proof");
  fs.writeFileSync(source, harness);
  execFileSync(rustc, ["--edition=2021", "--test", source, "-o", binary], { stdio: "inherit" });
  execFileSync(binary, [], { stdio: "inherit" });
  console.log(`${rows.length} shared lock cases passed independent Ajv and exact native dispatch`);
} finally {
  fs.rmSync(scratch, { recursive: true, force: true });
}
