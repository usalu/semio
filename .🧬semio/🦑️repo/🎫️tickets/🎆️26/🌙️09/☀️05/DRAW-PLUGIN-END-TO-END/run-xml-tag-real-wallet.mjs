import { readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const run = process.argv[2] ?? "wTHqniY";
const generated = join(ticket, "🗑️generated");
const prepare = Bun.spawn([process.execPath, join(ticket, "prepare-xml-funded-stack-harness.mjs")], { stdout: "inherit", stderr: "inherit" });
if (await prepare.exited) process.exit(1);
const harness = await readFile(join(generated, "xml-funded-stack-harness.rs"), "utf8");
const first = harness.indexOf("mod schema");
const last = harness.indexOf("use codec::cursor::{XmlDocumentCursor,XmlStackAdvance,XmlCursorStep};");
if (first < 0 || last < first) throw Error("changed harness anchors");
const body = harness.slice(first, last);
await writeFile(join(generated, "xml-real-value.rs"), body);
await writeFile(join(generated, "xml-real-wallet.rs"), body + "\n" + await readFile(join(ticket, "xml-tag-real-wallet-test.rs"), "utf8"));
const retirement = Bun.spawn([process.execPath, join(ticket, "prepare-xml-tag-retirement.mjs")], { stdout: "inherit", stderr: "inherit" });
if (await retirement.exited) process.exit(1);
const records = (await readFile(join(".cache/b/r/m/components/runs", run, "l/cargo-prototype-00-lean.jsonl"), "utf8")).split("\n");
const directories = new Set(), libraries = [];
for (const line of records) {
    let record;
    try { record = JSON.parse(line); } catch { continue; }
    if (record.reason !== "compiler-artifact") continue;
    for (const file of record.filenames ?? []) {
        if (file.includes("wasm32") || !await Bun.file(file).exists()) continue;
        directories.add(dirname(file));
        if (record.target.name === "semio_framework_value") libraries.push(file);
    }
}
if (!libraries.some(file => file.endsWith(".rlib")) || !libraries.some(file => file.endsWith(".rmeta"))) throw Error("native framework value artifacts unavailable");
const rust = join(process.env.HOME, ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
for (const name of ["wallet", "retirement"]) {
    const binary = join(generated, "xml-real-" + name + "-test");
    const args = ["--edition=2021", "--crate-name", "xml_real_" + name, "--test", "-Awarnings", join(generated, "xml-real-" + name + ".rs"), "-o", binary,
        ...libraries.flatMap(file => ["--extern", "semio_framework_value=" + file]),
        ...[...directories].flatMap(directory => ["-L", "dependency=" + directory])];
    const compile = Bun.spawn([rust, ...args], { stdout: "inherit", stderr: "inherit" });
    if (await compile.exited) process.exit(1);
    const test = Bun.spawn([binary], { stdout: "inherit", stderr: "inherit" });
    if (await test.exited) process.exit(1);
}
