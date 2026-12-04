/** 🗂️ THE one resolver for the bundled generation3d examples' committed `example-geometry` fixture.
 * The fixture location is NOT restated here: it is `EXAMPLE_FIXTURE_PATH`, the constant the TypeScript
 * twin of the native lane (`📚️examples/🧪️tests/🧩️geometry/🟦️.ts`) declares and the Rust lane mirrors with
 * `include_str!`, stated once relative to each example's root. The examples root is derived from this
 * file's own position, never from an absolute path.
 *
 * @see 🐍️example-oracle.mjs, 🐍️wgpu-example-matrix-probe.mjs, 🐍️wgpu-world3d-interaction-probe.mjs
 */
import { readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const REPO_ROOT = resolve(import.meta.dirname ?? import.meta.dir, "..", "..", "..", "..", "..", "..", "..");
const EXAMPLES_SEGMENTS = ["✏️s", "🔌️plugins", "🌀️procedural", "🗿️artifacts", "🧊️generation3d", "🏅️standards", "🔖️1", "🪆️subsets", "✳️any", "📚️examples"];

export const EXAMPLES_DIR = join(REPO_ROOT, ...EXAMPLES_SEGMENTS);
export const EXAMPLES_RELATIVE = join(...EXAMPLES_SEGMENTS);

/** 📒️ Reads the browser descriptor's authored Generation3D dialect and English picker labels. */
export function loadGeneration3dCatalogue() {
  const descriptor = JSON.parse(readFileSync(join(REPO_ROOT, "🌎️hub", "🧩️compositions", "🌀️procedural", "🧩️component", "🔣️.json"), "utf8"));
  return descriptor.manifest.examples
    .filter(({ dialect }) => dialect.artifactKind === "s.procedural.generation3d" && dialect.standard === "1" && dialect.subset === "*")
    .map(({ id, label }) => ({ id, label: label.native.en }));
}

/** 📋️ Checks that the mounted picker lists each authored example exactly once. */
export function gradeExampleRoster(authored, listed) {
  const expected = new Set(authored);
  const observed = new Set(listed);
  const missing = authored.filter(label => !observed.has(label));
  const unexpected = [...observed].filter(label => !expected.has(label));
  const duplicates = [...observed].filter(label => listed.indexOf(label) !== listed.lastIndexOf(label));
  return { ok: authored.length > 0 && expected.size === authored.length && !missing.length && !unexpected.length && !duplicates.length, missing, unexpected, duplicates };
}
export const { EXAMPLE_FIXTURE_PATH } = await import(pathToFileURL(join(EXAMPLES_DIR, "🧪️tests", "🧩️geometry", "🟦️.ts")).href);

/** 📥️ The parsed fixture of one example directory entry, or `null` when it carries none. */
export const readExampleFixture = (entry, dir = EXAMPLES_DIR) => {
  try {
    return JSON.parse(readFileSync(join(dir, entry, EXAMPLE_FIXTURE_PATH), "utf8"));
  } catch {
    return null;
  }
};

/** 🔎️ The fixture of the example whose directory name ends with `slug` (directories carry an emoji prefix). */
export const exampleFixtureFor = (slug, dir = EXAMPLES_DIR) => {
  try {
    const entry = readdirSync(dir).find((name) => name.endsWith(slug));
    return entry ? readExampleFixture(entry, dir) : null;
  } catch {
    return null;
  }
};

/** 📚️ Every example directory entry that carries a fixture. */
export const exampleEntries = (dir = EXAMPLES_DIR) => readdirSync(dir).filter((entry) => readExampleFixture(entry, dir) !== null);
