import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const engine = resolve(process.argv[2] ?? "✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust");
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "room-shell-"));
try {
  const fixture = await Bun.file(join(engine, "room-shell.fixture.json")).json();
  const productionTests = await Bun.file(join(engine, "tests", "room_shell.rs")).text();
  const original = productionTests.slice(productionTests.indexOf("    assert_eq!"));
  const literal = value => Array.isArray(value) ? "[" + value.map(literal).join(", ") + "]" : String(value) + "_f64";
  const source = join(folder, "room-shell.rs");
  const executable = join(folder, process.platform === "win32" ? "room-shell.exe" : "room-shell");
  await writeFile(source, [
    "#[path = " + JSON.stringify(join(engine, "src", "room_shell.rs")) + "] mod room_shell;",
    "use room_shell::{dimensions, triangles};",
    "#[test] fn shared_shoebox_fixture_and_invalid_shells() {",
    "  let faces = " + literal(fixture.triangles) + ".to_vec();",
    "  let expected = " + literal(fixture.dimensions) + ";",
    original,
  ].join("\n"));
  for (const command of [
    ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "--test", source, "-o", executable],
    [executable],
  ]) {
    const child = Bun.spawn(command, { stdout: "inherit", stderr: "inherit" });
    if (await child.exited !== 0) throw new Error("Geometry fixture failed");
  }
} finally {
  await rm(folder, { recursive: true, force: true });
}
