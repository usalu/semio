import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const [hostArgument, draft, logArgument] = process.argv.slice(2, 5);
const host = resolve(hostArgument);
const cargoLog = resolve(logArgument);
const filter = process.argv[5];
const generated = join(import.meta.dirname, "🗑️generated");
const scratch = mkdtempSync(join(generated, "host-typecheck-"));
try {
  const source = readFileSync(join(host, "🦀️.rs"), "utf8");
  const structure = readFileSync(join(host, "🧩️structured/🦀️.rs"), "utf8");
  let ownerPath = join(host, "🧩️structured/📥️source/🦀️.rs");
  if (draft !== "-") {
    const owner = readFileSync(resolve(draft), "utf8");
    const draftModule = owner.match(/pub mod source \{\n([\s\S]*)\}\s*$/u);
    assert.ok(draftModule, "Expected the outer draft source module");
    ownerPath = "owner.rs";
    writeFileSync(join(scratch, ownerPath), draftModule[1]);
  }

  const redirect = (text, original, replacement) => {
    const declaration = [`#[path = "${original}"]`, `#[path="${original}"]`].find(path => text.includes(path));
    assert.ok(declaration, `Missing path declaration for ${original}`);
    return text.replace(declaration, `#[path = ${JSON.stringify(replacement)}]`);
  };
  let crateRoot = redirect(source, "🧩️structured/🦀️.rs", "structured.rs");
  let structureRoot = redirect(structure, "📥️source/🦀️.rs", ownerPath);
  if (filter !== undefined) {
    for (const path of ["🧪️tests/🦀️.rs", "🧪️testkit/🦀️.rs"]) {
      crateRoot = redirect(crateRoot, path, join(host, path));
    }
    const structureTests = "🧪️tests/🧩️structured/🦀️.rs";
    structureRoot = redirect(structureRoot, `../${structureTests}`, join(host, structureTests));
  }
  writeFileSync(join(scratch, "🦀️.rs"), crateRoot);
  writeFileSync(join(scratch, "structured.rs"), structureRoot);

  const invocation = readFileSync(cargoLog, "utf8").split("\n").findLast(line =>
    line.includes("--crate-name semio_plugin_host_configuration") && line.includes("--extern"));
  assert.ok(invocation, "The stock verbose log has no host compiler invocation");
  const names = [
    "semio_plugin_decl_emission",
    "semio_framework_job",
    "semio_plugin_job_receiving",
    "semio_framework_value",
    "semio_framework_pack_json",
  ];
  if (filter !== undefined) {
    names.push("serde_json", "semio_framework_trace", "semio_framework_value_testing_allocator");
  }
  const outputs = [...invocation.matchAll(/--extern[ =]+([a-z0-9_]+)=([^\s`'"]+)/gu)];
  const externs = names.flatMap(name => {
    const files = [...new Set(outputs.filter(match => match[1] === name)
      .map(match => match[2]).filter(file => filter !== undefined || file.endsWith(".rmeta")))];
    assert.ok(files.length && files.every(existsSync), `Missing held compiler output for ${name}`);
    return files.flatMap(file => ["--extern", `${name}=${file}`]);
  });
  const paths = [...invocation.matchAll(/(?:^|\s)-L\s+((?:dependency|native)=[^\s`'"]+)/gu)]
    .flatMap(match => ["-L", match[1]]);
  assert.ok(paths.length, "Missing dependency paths in stock compiler invocation");
  const argumentsFile = join(scratch, "rustc.rsp");
  const output = join(scratch, filter === undefined ? "host.rmeta" : "host-tests");
  const mode = filter === undefined ? ["--crate-type=lib", "--emit=metadata"] : ["--test", "-C", "debuginfo=0"];
  const args = [
    "--edition=2021", "--crate-name", "semio_plugin_host_configuration",
    ...mode, ...paths, ...externs, "-o", output, join(scratch, "🦀️.rs"),
  ];
  assert.ok(args.every(arg => !/[\r\n]/u.test(arg)), "Unexpected line break in compiler arguments");
  writeFileSync(argumentsFile, args.join("\n") + "\n");
  const result = spawnSync("repo", [
    "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", `@${argumentsFile}`,
  ], { stdio: "inherit" });
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
  if (result.status === 0 && filter !== undefined) {
    const selected = filter === "--all" ? [] : [filter];
    const tests = spawnSync(output, ["--test-threads=1", ...selected], {
      stdio: "inherit",
      env: { ...process.env, RUST_MIN_STACK: process.env.RUST_MIN_STACK ?? "67108864" },
    });
    if (tests.error) throw tests.error;
    process.exitCode = tests.status ?? 1;
  }
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
