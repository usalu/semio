import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";

const source = await Bun.file(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️native-extension-store/🦀️.rs", import.meta.url)).text();
const lock = source.slice(source.indexOf("fn extension_publication_lock("), source.indexOf("struct NativeGenerationStage"));
assert(lock.length > 100 && lock.includes("lock_shared()"));
assert.ok(source.indexOf('write_watch_marker(root, serde_json::json!({ "kind": "installed"') < source.indexOf("publish_pointer(&out.join(NATIVE_EXTENSION_INSTALL_META)"));

const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "nl-"));
const harness = join(root, "lock.rs");
const executable = join(root, process.platform === "win32" ? "lock.exe" : "lock");
const children: ReturnType<typeof Bun.spawn>[] = [];
const database = join(root, "oracle.db");
const oracle = new Database(database, { create: true });

async function waitFor(path: string) {
  const deadline = performance.now() + 3000;
  while (!await Bun.file(path).exists()) {
    assert(performance.now() < deadline, `missing test barrier ${path}`);
    await Bun.sleep(10);
  }
}

try {
  writeFileSync(harness, `
use std::path::Path;
fn refuse_symlink(path: &Path) -> Result<(), String> {
    if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) { Err("symlink".into()) } else { Ok(()) }
}
${lock}
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let root = Path::new(&args[1]);
    let slot = Path::new(&args[3]);
    std::fs::write(root.join(slot).with_extension("started"), []).unwrap();
    let _lease = extension_publication_lock(root, args[2] == "exclusive").unwrap();
    std::fs::write(root.join(slot).with_extension("held"), []).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
    while !root.join(slot).with_extension("release").is_file() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
`);
  const compiler = Bun.spawn(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", harness, "-o", executable], { stdout: "inherit", stderr: "inherit" });
  assert.equal(await compiler.exited, 0);
  oracle.exec("create table registry (id integer primary key); insert into registry values (1)");
  for (const [mode, concurrent] of [["exclusive", false], ["shared", true]] as const) {
    const first = Bun.spawn([executable, root, mode, "first-" + mode], { stderr: "inherit" });
    children.push(first);
    await waitFor(join(root, "first-" + mode + ".held"));
    const second = Bun.spawn([executable, root, "shared", "second-" + mode], { stderr: "inherit" });
    children.push(second);
    await waitFor(join(root, "second-" + mode + ".started"));
    oracle.exec(mode === "exclusive" ? "begin exclusive" : "begin");
    const reader = new Database(database);
    reader.exec("pragma busy_timeout = 0");
    const sql = () => reader.query("select id from registry").get();
    if (concurrent) {
      assert.deepEqual(sql(), { id: 1 });
      await waitFor(join(root, "second-" + mode + ".held"));
    } else {
      assert.throws(sql, /locked/u);
      assert.equal(await Bun.file(join(root, "second-" + mode + ".held")).exists(), false);
    }
    reader.close();
    oracle.exec("rollback");
    writeFileSync(join(root, "first-" + mode + ".release"), "");
    await waitFor(join(root, "second-" + mode + ".held"));
    writeFileSync(join(root, "second-" + mode + ".release"), "");
    assert.deepEqual(await Promise.all([first.exited, second.exited]), [0, 0]);
  }
  console.log("The production Rust lease matched SQLite for shared coexistence and exclusive publication");
} finally {
  for (const child of children) if (child.exitCode === null) child.kill();
  await Promise.all(children.map(child => child.exited));
  oracle.close();
  rmSync(root, { recursive: true, force: true });
}
