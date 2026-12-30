/** 📃️ Checks the command ingress budget through the live Rust package exports and browser wire rules. */
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join, resolve } from "node:path";

const root = process.argv[2] ?? ".";
const trace = "🧰️framework/🔨️modules/⏱️trace/🧮️memory/🦀️.rs";
const wire = "🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs";
const replica = "🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs";
const kernel = "🧰️framework/🔨️modules/🎠️kernel/🦀️.rs";
const facade = "🧰️framework/📦️packages/🦀️rust/🦀️.rs";
const reactor = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs";
const browser = "🧰️framework/🔨️modules/🎭️actor/📮️shard-client";
const read = (file: string) => Bun.file(join(root, file)).text();
const [limits, wireSource, replicaSource, kernelSource, facadeSource, reactorSource] = await Promise.all(
  [trace, wire, replica, kernel, facade, reactor].map(read),
);
const { rows } = await Bun.file(join(browser, "🧪️tests/📥️command-ingress-pages/🗃️archive.json")).json() as {
  rows: { kind: number; bytes: number; admitted: boolean }[];
};
const { shardCommandMaximumPages } = await import(resolve(browser, "📜️wire/🟦️.ts"));
const { ACTOR_BYTE_PAGE_BYTES } = await import(resolve(browser, "..", "📃️page/🟦️.ts"));
const names = ["command_maximum_pages", "COMMAND_PAGE_MAXIMUM_BYTES"];
const laneConstant = (name: string) => {
  const match = limits.match(new RegExp(`^pub const ${name}: usize = .*?;`, "m"));
  assert(match, name);
  return match[0];
};
const exports = (source: string, from: string) => {
  const declarations = source.split(from).slice(1);
  assert(declarations.length, from);
  return [...new Set(declarations.flatMap(declaration => declaration.split("};")[0]!.split(","))
    .map(token => token.trim()).filter(token => names.includes(token)))];
};
const reexports = (prefix: string, symbols: string[]) => symbols.length ? `pub use ${prefix}::{${symbols.join(",")}};` : "";
const budget = wireSource.slice(wireSource.indexOf("pub const COMMAND_PAGE_MAXIMUM_BYTES:"), wireSource.indexOf("pub const COMMAND_BATCH_MAXIMUM_ITEMS:"));
assert(budget.includes("pub const fn command_maximum_pages"));
const guard = reactorSource.match(/^\s*\|\| (cursor\.page_count as usize > [^\n]*command_maximum_pages\(cursor\.kind\))$/mu)?.[1];
assert(guard, "the running reactor must use the generated wire budget");
const vectors = rows.map(({ kind, bytes, admitted }) => {
  const pages = Math.ceil(bytes / ACTOR_BYTE_PAGE_BYTES);
  assert.equal(pages <= shardCommandMaximumPages(kind), admitted, `browser wire kind ${kind}, ${bytes} bytes`);
  return `(${kind},${pages},${admitted})`;
});
const program = `
mod semio_framework_trace {
    ${laneConstant("GUEST_HOST_ANSWER_CEILING_BYTES")}
    ${laneConstant("DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES")}
}
mod wire_budget { use crate::semio_framework_trace; ${budget} }
mod replication { pub mod wire { pub mod command_ingress {
    ${reexports("crate::wire_budget", exports(replicaSource.split("pub mod command_ingress {")[1]!.split("pub mod local_interaction {")[0]!, "pub use semio_framework_replication_command_ingress::{"))}
} } }
mod shared_kernel {
    ${reexports("crate::replication::wire::command_ingress", exports(kernelSource, "pub use ::replication::wire::command_ingress::{"))}
}
mod semio_framework { pub mod kernel {
    ${reexports("crate::shared_kernel", exports(facadeSource, "pub use semio_framework_kernel::{"))}
} }
struct Cursor { kind: u8, page_count: usize }
fn main() {
    for (kind, page_count, admitted) in [${vectors.join(",")}] {
        let cursor = Cursor { kind, page_count };
        assert_eq!(!(${guard}), admitted, "{kind}, {page_count}");
    }
}
`;
const out = join(import.meta.dir, "🗑️generated", "command-page-budget");
await mkdir(out, { recursive: true });
const source = join(out, "budget.rs");
const binary = join(out, process.platform === "win32" ? "budget.exe" : "budget");
await Bun.write(source, program);
const compiled = Bun.spawnSync(["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", source, "-o", binary]);
assert.equal(compiled.exitCode, 0, compiled.stdout.toString() + compiled.stderr.toString());
const checked = Bun.spawnSync([binary]);
assert.equal(checked.exitCode, 0, checked.stdout.toString() + checked.stderr.toString());
console.log(`${rows.length} shared command page boundaries match the compiled Rust ingress and browser wire`);
