/** 🧪 Runs the exact compile-slot prefix function against deterministic filesystem snapshots. */
import assert from "node:assert/strict";
import {join} from "node:path";

const root = process.cwd();
const lock = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts");
const identity = join(root, "🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts");
const {parseProcessIdentityV1} = await import(identity);
const source = await Bun.file(lock).text();
const start = source.indexOf("function blockedTicketPrefixV1(");
const end = source.indexOf("\n}\n", start) + 2;
assert(start >= 0 && end > start);
const allocate = new Function(
  "readdirSync", "readFileSync", "parseProcessIdentityV1", "join", "stale", "policy",
  new Bun.Transpiler({loader: "ts"}).transformSync(source.slice(start, end)) + "\nreturn blockedTicketPrefixV1;",
);
const vectors = await Bun.file(join(import.meta.dir, "compile-slot-vanished.json")).json();
for (const row of vectors) {
  const prefix = allocate(
    () => Object.keys(row.entries).reverse(),
    (_path: string) => {
      const entry = _path.split(/[\\/]/u).at(-1)!;
      const outcome = row.entries[entry];
      if (typeof outcome === "number" || outcome === "wrong-token") {
        return JSON.stringify({pid: 10, startMs: 42, token: outcome === "wrong-token" ? "another" : entry, atMs: 7, count: outcome === "wrong-token" ? 1 : outcome});
      }
      if (outcome === "broken") return "not-json";
      throw Object.assign(new Error(outcome), {code: outcome});
    },
    parseProcessIdentityV1, join, () => false, {slot: {staleMilliseconds: 60_000}},
  );
  const actual = prefix("tickets", 100, row.until);
  assert.equal(Number.isFinite(actual) ? actual : null, row.blocked, row.id);
  const eligible = Array.from({length: row.slots}, (_, index) => index).filter(index => index >= actual);
  assert.deepEqual(eligible, row.eligible, row.id);
}
console.log(vectors.length, "compile-slot prefix fixtures matched");
