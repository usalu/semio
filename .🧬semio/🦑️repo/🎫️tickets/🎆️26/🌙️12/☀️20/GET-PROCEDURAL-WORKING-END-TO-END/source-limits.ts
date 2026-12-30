/** 📏️ Judges the Rust source closure of every workspace crate that the given `cargo metadata` files resolve, with the functions and the policy the component pass admits sources with, without compiling: `source-limits.ts <tree> <plan.json>`.
 * @see ./source-limits.py */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve, sep } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustEmbeddedCeilingV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { cargoSourceBoundaryExcessV1, cargoSourceBoundaryPressureV1, effectiveCargoSourceBoundaryV1, mergeCargoCfgFeaturesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";

const [tree, planPath] = process.argv.slice(2) as [string, string];
const plan = JSON.parse(readFileSync(planPath, "utf8")) as { metadata: string; platform: string | null; selections: { title: string; tree: string }[] }[];
const boundary = (function find(value: unknown): any {
  if (value && typeof value === "object") {
    if ("sourceBoundary" in value) return (value as any).sourceBoundary;
    for (const child of Object.values(value)) { const found = find(child); if (found) return found; }
  }
})(policy);
const kinds = (target: { kind: string[] }): string | undefined => target.kind.includes("proc-macro") ? "proc-macro" : target.kind.includes("custom-build") ? "build-script" : target.kind.some((kind) => ["lib", "rlib", "cdylib", "staticlib", "dylib"].includes(kind)) ? "library" : undefined;
const cfgs = new Map<string, string[]>();
const cfg = (platform: string | null): string[] => {
  const key = platform ?? "";
  if (!cfgs.has(key)) cfgs.set(key, execFileSync("rustc", ["--print", "cfg", ...(platform ? ["--target", platform] : [])], { cwd: tree, encoding: "utf8" }).trim().split("\n"));
  return cfgs.get(key)!;
};
const digest = (path: string): string => existsSync(path) ? createHash("sha256").update(readFileSync(path)).digest("hex") : "";
const unchanged = (row: { inputs?: [string, string][] }): boolean => Array.isArray(row.inputs) && row.inputs.every(([path, sha]) => digest(resolve(tree, path)) === sha);
const checkpoint = resolve(dirname(planPath), "..", "source-limits.judged"), done = new Map<string, any>(existsSync(checkpoint) ? readFileSync(checkpoint, "utf8").split("\n").filter(Boolean).map((line) => { const row = JSON.parse(line); return [row.key, row]; }) : []);
const analysis = createRustSourceAnalysisV1(4194304), judged = new Map<string, { row: string; component: boolean; over: boolean }>(), unread = new Set<string>();
let crates = 0;

for (const { metadata, platform, selections } of plan) {
  const data = JSON.parse(readFileSync(metadata, "utf8"));
  const packages = new Map<string, any>(data.packages.filter((each: any) => each.source === null).map((each: any) => [dirname(each.manifest_path), each]));
  const units = new Map<string, { owner: any; features: string[] }>();
  for (const selection of selections) for (const line of readFileSync(selection.tree, "utf8").split("\n")) {
    const found = /\((\/[^)]*)\)[^\t]*\t(.*)$/u.exec(line), owner = found && packages.get(found[1]!);
    if (!owner) continue;
    const features = found![2]!.replace(/ \(\*\)$/u, "").split(",").filter(Boolean).sort();
    units.set(`${found![1]}|${features.join(",")}`, { owner, features });
  }
  for (const { owner, features } of units.values()) {
    for (const target of owner.targets) {
      const kind = kinds(target);
      if (!kind) continue;
      const manifest = relative(tree, owner.manifest_path).split(sep).join("/"), key = [manifest, relative(tree, target.src_path).split(sep).join("/"), target.name, kind, platform, features.join(",")].join("|");
      const component = true;
      const kept = done.get(key);
      if (kept && unchanged(kept)) { if (kept.row) console.log(kept.row); judged.set(key, { row: kept.row, component: component || kept.component, over: kept.over }); crates += 1; continue; }
      if (judged.has(key)) { judged.get(key)!.component ||= component; continue; }
      const root = tree, manifestDirectory = dirname(owner.manifest_path), limits = effectiveCargoSourceBoundaryV1(boundary, owner.metadata?.semio?.["rust-source-boundary"] ?? null, { manifest, packageName: owner.name, target: target.name, kind: kind as never });
      let inputs;
      const read: [string, string][] = [];
      try {
        inputs = await readRustSourceClosureV1([relative(root, target.src_path).split(sep).join("/")], root, mergeCargoCfgFeaturesV1(cfg(kind === "library" ? platform : null), features), async (path: string) => { const at = resolve(root, path); read.push([relative(tree, at).split(sep).join("/"), digest(at)]); return existsSync(at) ? readFileSync(at) : null; }, { manifestDirectory }, analysis, false);
      } catch (error) { unread.add(`${owner.name} (${kind}): ${String((error as Error).message).split("\n")[0]!.slice(0, 160)}`); judged.set(key, { row: "", component, over: false }); continue; }
      crates += 1;
      const { embedded, ...authored } = rustSourceCountsV1(inputs);
      const over = cargoSourceBoundaryExcessV1(limits, authored), near = cargoSourceBoundaryPressureV1(limits, authored);
      const heavy = embedded && (embedded.bytes > rustEmbeddedCeilingV1.bytes || embedded.files > rustEmbeddedCeilingV1.files);
      const row = over.length || heavy ? `OVER ${owner.name} (${kind}): lines ${authored.lines}/${limits.maxActiveLines}, files ${authored.files}/${limits.maxSourceFiles}, bytes ${authored.bytes}/${limits.maxSourceBytes}${heavy ? `, embedded ${embedded.files} files ${embedded.bytes} bytes` : ""} [${[...over, ...heavy ? ["embedded"] : []].join(",")}] ${manifest}`
        : near.length ? `near ${owner.name} (${kind}): ${near.map((each) => `${each.count} ${each.observed}/${each.limit} (${Math.round(each.observed * 100 / each.limit)}%)`).join(", ")}` : "";
      judged.set(key, { row, component, over: Boolean(over.length || heavy) });
      appendFileSync(checkpoint, JSON.stringify({ key, row, component, over: Boolean(over.length || heavy), inputs: read }) + "\n");
      if (row) console.log(`[source-limits] ${component ? "closure" : "outside"} ${row}`);
      if (crates % 200 === 0) console.log(`[source-limits] ${crates} judged`);
    }
  }
}
const rows = [...judged.values()].filter((each) => each.row);
console.log(`[source-limits] component selections: ${rows.filter((each) => each.over).length} over, ${rows.filter((each) => !each.over).length} above 90 %`);
for (const each of rows.sort((left, right) => Number(right.over) - Number(left.over))) console.log("  " + each.row);
for (const line of [...unread].slice(0, 20)) console.log(`[source-limits] unread ${line}`);
console.log(`[source-limits] ${crates} crate targets judged, ${unread.size} unread`);
process.exit(rows.some((each) => each.component && each.over) ? 1 : 0);
