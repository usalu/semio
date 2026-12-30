/** 🧪️ Compares the exact Rust scheduling functions with the neutral corpus and Python oracle. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";

const owner = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission";
const source = readFileSync(resolve(owner, "🦀️.rs"), "utf8");
const cases = resolve(owner, "🧪️tests/🧵️frontend-threads");
const fixture = join(cases, "🔣️.json");
const corpus = JSON.parse(readFileSync(fixture, "utf8"));
const validation = new Ajv({ strict: false }).compile(JSON.parse(readFileSync(join(cases, "🧬️schema/🔣️.json"), "utf8")));
assert.ok(validation(corpus), JSON.stringify(validation.errors));
const independent = JSON.parse(execFileSync("python3", [join(cases, "🐍️.py"), fixture], { encoding: "utf8" }));
assert.deepEqual(independent, corpus.cases.map(row => row.expected));
const pick = (start, end) => {
  const offset = source.indexOf(start);
  const stop = source.indexOf(end, offset);
  assert.ok(offset >= 0 && stop > offset);
  return source.slice(offset, stop);
};
const dir = mkdtempSync(join(fileURLToPath(new URL("./🗑️generated/", import.meta.url)), "compiler-thread-law-"));
try {
  const input = join(dir, "witness.rs");
  const binary = join(dir, process.platform === "win32" ? "witness.exe" : "witness");
  writeFileSync(input, [
    "use std::ffi::OsString; use std::io::{BufRead, BufReader};",
    pick("fn bounded_threads(", "/// 🗂️ Creates a fresh bounded response"),
    pick("const SERIAL_CRATES", "/// 🎟️ The admitted parallelism of this run"),
    'fn main() { let mut input = std::env::args_os().skip(1); let tokens = input.next().unwrap().to_string_lossy().parse::<usize>().ok(); let args: Vec<_> = input.collect(); let (threads, serial, link) = compiler_parallelism(&args, tokens).unwrap(); let mut bounded = bounded_threads(&args, Some(threads)); if serial { bounded.extend(["-Z", "no-parallel-backend"].map(OsString::from)); } if link { bounded.extend(["-C", "link-arg=--threads=1"].map(OsString::from)); } for token in bounded { println!("{}", token.to_string_lossy()); } }',
  ].join("\n"));
  execFileSync("rustc", ["--edition=2021", input, "-o", binary]);
  for (const { id, tokens, args, expected } of corpus.cases) {
    const actual = execFileSync(binary, [tokens === null ? "" : String(tokens), ...args], { encoding: "utf8" }).split(/\r?\n/).slice(0, -1);
    assert.deepEqual(actual, expected, id);
  }
  console.log(JSON.stringify({ cases: corpus.cases.length, implementations: ["Rust", "Python"], schema: "Ajv" }));
} finally { rmSync(dir, { recursive: true, force: true }); }
