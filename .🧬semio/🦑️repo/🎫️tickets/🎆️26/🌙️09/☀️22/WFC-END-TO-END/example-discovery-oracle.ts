import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, rmdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import glob from "fast-glob";

const fixture = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/📚️examples/🧫️fixtures/🔣️.json");
const example = JSON.parse(readFileSync(fixture, "utf8")).cases.find((entry: { id: string }) => entry.id === "subset-example-discovery");
assert.ok(example);

const generated = join(import.meta.dir, "🗑️generated");
mkdirSync(generated, { recursive: true });
const scratch = mkdtempSync(join(generated, "example-"));
const pattern = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/*/🏅️standards/*/🪆️subsets/*";
const options = { onlyDirectories: true, followSymbolicLinks: false, ignore: ["**/📚️examples/🧪️tests", "**/📚️examples/📦️packages"] };

try {
  for (const [file, contents] of Object.entries<string>(example.files)) {
    const destination = join(scratch, file);
    mkdirSync(dirname(destination), { recursive: true });
    writeFileSync(destination, contents);
  }
  const paths = glob.sync([`${pattern}/📚️examples/*`, `${pattern}/✏️editor/📚️examples/*`], { ...options, cwd: scratch });
  paths.sort((left, right) => Buffer.compare(Buffer.from(left), Buffer.from(right)));
  const lines = paths.map((path) => {
    const present = (name: string) => existsSync(join(scratch, path, name)) ? "yes" : "no";
    return `${path}  leaf=${present("🦀️.rs")} assets=${present("🖼️assets")} tests=${present("🧪️tests")} slug=${path.split("/").at(-1)}`;
  });
  assert.deepEqual([...lines, `[examples.list] ${paths.length} example unit(s)`], example.runs[0].out);
  const realPaths = glob.sync(`${pattern}/📚️examples/*`, options);
  assert.equal(realPaths.length, 13);
  assert.deepEqual(new Set(realPaths.map((path) => path.split("/")[4])), new Set(["◻️2d", "🔲️grid2d", "🖼️bitmap", "🧊️3d", "🧱️grid3d"]));
  console.log("WFC example discovery fixture matches fast-glob. Live checkout has 13 examples across 5 artifacts.");
} finally {
  rmSync(scratch, { recursive: true });
  try { rmdirSync(generated); } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOTEMPTY") throw error;
  }
}
