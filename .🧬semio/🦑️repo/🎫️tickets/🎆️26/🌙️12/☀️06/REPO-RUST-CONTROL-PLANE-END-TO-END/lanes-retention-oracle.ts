/** 🧪️ TypeScript oracle of the native lane retention: runs `retainLaneOutputsV1` and `withLaneRetentionV1` on fixed trees and dumps what they leave behind (the lane ledger, the shared ledger, the report lines, the recorded destination) into the vectors the Rust tests equal.
 * Run: node --experimental-transform-types lanes-retention-oracle.ts
 */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, truncateSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const unit = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache");
const retention = await import(join(unit, "🧵️lane/📤️retention/🟦️.ts"));
const lane = await import(join(unit, "🧵️lane/🟦️.ts"));
const out = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🧫️fixtures/🔣️.json");

const sha = (bytes: Buffer | string) => createHash("sha256").update(bytes).digest("hex");
type Files = Record<string, string | { sparse: number }>;
const receipt = (name: string) => "cargo-unit-provenance-" + name + ".json";
const put = (directory: string, files: Files) => {
  mkdirSync(directory, { recursive: true });
  for (const [name, body] of Object.entries(files)) {
    if (typeof body === "string") writeFileSync(join(directory, name), body);
    else { writeFileSync(join(directory, name), ""); truncateSync(join(directory, name), body.sparse); }
  }
};
const listing = (directory: string) => {
  if (!existsSync(directory)) return null;
  return Object.fromEntries(readdirSync(directory).sort().map((name) => {
    const path = join(directory, name);
    try { const bytes = readFileSync(path); return [name, bytes.length > 4096 ? "sha:" + sha(bytes) : bytes.toString("utf8")]; } catch { return [name, "<not a file>"]; }
  }));
};
const scrub = (text: string, base: string) => text.split(base).join("<root>");

const retainCases: { name: string; lane: Files; shared: Files; extra?: "links" }[] = [
  { name: "a fresh ledger is published whole and the lane is emptied", lane: { [receipt("a")]: "A", [receipt("b")]: "BB" }, shared: {} },
  { name: "same bytes are dropped, other bytes are conflicts and stay, new names are published", lane: { [receipt("1")]: "same", [receipt("2")]: "mine", [receipt("3")]: "new" }, shared: { [receipt("1")]: "same", [receipt("2")]: "theirs" } },
  { name: "other names, directories and links are ignored and a receipt over the file bound is refused", lane: { "notes.txt": "x", [receipt("big")]: { sparse: 134217729 }, [receipt("ok")]: "ok" }, shared: {}, extra: "links" },
  { name: "six conflicts report four names", lane: Object.fromEntries(["1", "2", "3", "4", "5", "6"].map((id) => [receipt(id), "lane" + id])), shared: Object.fromEntries(["1", "2", "3", "4", "5", "6"].map((id) => [receipt(id), "other" + id])) },
  { name: "nothing to retain", lane: {}, shared: { [receipt("x")]: "x" } },
];
const retains = [];
for (const row of retainCases) {
  const base = mkdtempSync(join(tmpdir(), "retention-oracle-")), laneBuild = join(base, "lane/b"), shared = join(base, "shared/b");
  try {
    put(join(laneBuild, "semio-cargo-provenance"), row.lane);
    if (Object.keys(row.shared).length) put(join(shared, "semio-cargo-provenance"), row.shared);
    if (row.extra === "links") { mkdirSync(join(laneBuild, "semio-cargo-provenance", receipt("dir"))); symlinkSync(join(laneBuild, "semio-cargo-provenance", receipt("ok")), join(laneBuild, "semio-cargo-provenance", receipt("link"))); }
    const lines: Record<string, string[]> = { en: [], de: [] };
    const summary: any = {};
    for (const language of ["en", "de"] as const) {
      if (language === "de") {
        const copy = mkdtempSync(join(tmpdir(), "retention-oracle-de-")), build = join(copy, "lane/b"), sharedCopy = join(copy, "shared/b");
        try {
          put(join(build, "semio-cargo-provenance"), row.lane);
          if (Object.keys(row.shared).length) put(join(sharedCopy, "semio-cargo-provenance"), row.shared);
          if (row.extra === "links") { mkdirSync(join(build, "semio-cargo-provenance", receipt("dir"))); symlinkSync(join(build, "semio-cargo-provenance", receipt("ok")), join(build, "semio-cargo-provenance", receipt("link"))); }
          retention.retainLaneOutputsV1({ lane: build, shared: sharedCopy, laneId: "lane1", language, report: (line: string) => lines.de.push(scrub(line, copy)) });
        } finally { rmSync(copy, { recursive: true, force: true }); }
      } else {
        Object.assign(summary, retention.retainLaneOutputsV1({ lane: laneBuild, shared, laneId: "lane1", language, report: (line: string) => lines.en.push(scrub(line, base)) }));
      }
    }
    const kept = (directory: string) => { const found = listing(directory); if (found === null) return null; return Object.fromEntries(Object.entries(found).map(([name, body]) => [name, body.startsWith("sha:") ? "sha" : body])); };
    retains.push({ name: row.name, lane: row.lane, shared: row.shared, links: row.extra === "links", summary: { published: summary.published, same: summary.same, conflicts: summary.conflicts, refused: summary.refused, bytes: summary.bytes }, lines, laneAfter: kept(join(laneBuild, "semio-cargo-provenance")), sharedAfter: kept(join(shared, "semio-cargo-provenance")) });
  } finally { rmSync(base, { recursive: true, force: true }); }
}

const wrapped: unknown[] = [];
const wrapCases: { name: string; lane: Files; shared: Files; body: "ok" | "fail"; marker?: boolean }[] = [
  { name: "a body that succeeds publishes its receipts after it and records the destination", lane: {}, shared: {}, body: "ok" },
  { name: "a body that fails still publishes its receipts and keeps its own error", lane: { [receipt("a")]: "A" }, shared: {}, body: "fail" },
  { name: "a conflict after a successful body is the error", lane: { [receipt("a")]: "mine" }, shared: { [receipt("a")]: "theirs" }, body: "ok" },
  { name: "a conflict after a failing body joins both errors", lane: { [receipt("a")]: "mine" }, shared: { [receipt("a")]: "theirs" }, body: "fail" },
  { name: "a ledger without a recorded destination is refused before the body", lane: { [receipt("a")]: "A" }, shared: {}, body: "ok", marker: false },
];
for (const row of wrapCases) {
  const store = realpathSync(mkdtempSync(join(tmpdir(), "retention-wrap-")));
  try {
    const cacheRoot = join(store, "u"), paths = lane.lanePathsV1(cacheRoot, "abc12"), shared = join(store, "b", "p");
    mkdirSync(paths.target, { recursive: true }); mkdirSync(paths.build, { recursive: true }); mkdirSync(shared, { recursive: true });
    put(join(paths.build, "semio-cargo-provenance"), row.lane);
    if (Object.keys(row.shared).length) put(join(shared, "semio-cargo-provenance"), row.shared);
    if (row.marker !== false && Object.keys(row.lane).length) writeFileSync(join(paths.target, "lane.ledger"), JSON.stringify({ version: 1, targetDirectory: realpathSync(paths.target), sharedBuild: shared }) + "\n");
    const lines: string[] = [];
    let released = 0, ran = false;
    const outcome = await retention.withLaneRetentionV1({ lane: { paths, release() { released++; } }, shared, language: "en", report: (line: string) => lines.push(scrub(line, store)) }, async () => { ran = true; if (row.body === "fail") throw new Error("body failed"); return "value"; }).then((value: string) => ({ value }), (error: any) => ({ error: error instanceof AggregateError ? { aggregate: error.errors.map((item: Error) => item.message) } : { message: error.message } }));
    const marker = existsSync(join(paths.target, "lane.ledger")) ? scrub(readFileSync(join(paths.target, "lane.ledger"), "utf8"), store) : null;
    const kept = (directory: string) => listing(directory);
    wrapped.push({ name: row.name, lane: row.lane, shared: row.shared, body: row.body, outcome, ran, released, lines, marker, laneAfter: kept(join(paths.build, "semio-cargo-provenance")), sharedAfter: kept(join(shared, "semio-cargo-provenance")) });
  } finally { rmSync(store, { recursive: true, force: true }); }
}
void dirname;

const model = JSON.parse(readFileSync(join(unit, "🧵️lane/📤️retention/🧪️tests/📤️retention-model/🔣️.json"), "utf8"));
writeFileSync(out, JSON.stringify({ version: 1, retains, wrapped, modelPolicy: model.policy }, null, 1) + "\n");
console.log("retention vectors written", out);
