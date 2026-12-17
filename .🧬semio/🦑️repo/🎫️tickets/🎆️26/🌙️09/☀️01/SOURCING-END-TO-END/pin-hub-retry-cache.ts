import { lstatSync, readFileSync, unlinkSync } from "node:fs";
import { join, resolve } from "node:path";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const cache = join(workspace, ".cache/b/r/m/u");
const unit = await import(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts"));
const plan = JSON.parse(readFileSync(join(import.meta.dir, "🗑️generated/hub-retry-cache-plan.json"), "utf8"));
const session = "sourcing-hub-retry-dec16";
const pinFile = join(unit.pinDirectoryV1(cache), session + ".jsonl");
const expected: Set<string> = new Set(plan.selected.map((row: { key: string }) => row.key));
if (plan.version !== 1 || expected.size !== plan.selected.length || expected.size < 1 || expected.size > 20 || [...expected].some(key => !/^[0-9a-f]{64}$/u.test(key))) throw Error("Exact bounded retry cache plan required");
const readPins = (): string[] => {
  try {
    const stat = lstatSync(pinFile);
    if (!stat.isFile() || stat.isSymbolicLink() || stat.size > 20 * 65) throw Error("Exact task pin file required");
    const keys = readFileSync(pinFile, "utf8").trim().split("\n").filter(Boolean);
    if (keys.some(key => !expected.has(key))) throw Error("Unexpected cache pin");
    return keys;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return [];
    throw error;
  }
};
const mode = process.argv[2];
if (mode === "--apply") {
  readPins();
  for (const key of expected) unit.pinUnitV1(cache, session, key);
  if (new Set(readPins()).size !== expected.size) throw Error("Incomplete cache pin");
} else if (mode === "--release") {
  if (readPins().length > 0) unlinkSync(pinFile);
} else if (mode !== "--verify") throw Error("Explicit retry cache mode required");
console.log(JSON.stringify({ mode, planned: expected.size, pinned: readPins().length }));
