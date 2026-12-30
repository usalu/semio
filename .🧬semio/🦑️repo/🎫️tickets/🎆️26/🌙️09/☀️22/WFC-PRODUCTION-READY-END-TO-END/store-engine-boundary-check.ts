import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import { parse } from "smol-toml";
import { effectiveCargoSourceBoundaryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
const cut = process.argv[2];
if (!cut) throw new Error("Held source directory is required");
const manifest = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📦️packages/🦀️rust/Cargo.toml", policyPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";
const policy = JSON.parse(await readFile(cut + "/" + policyPath, "utf8")).storage.sourceBoundary;
const metadata = parse(await readFile(cut + "/" + manifest, "utf8")) as any, own = metadata.package.metadata.semio["rust-source-boundary"];
const identity = { manifest, packageName: metadata.package.name, target: "semio_os_store_engine", kind: "library" };
const db = new Database(":memory:");
for (const [label, boundary, selected, expected] of [["exact held", own, identity, 262144], ["exact without own cap", null, identity, 270336], ["other target", null, { ...identity, target: "other" }, 262144], ["tighter owner", { ...own, maxSourceBytes: 200000 }, identity, 200000]] as const) {
 const result = effectiveCargoSourceBoundaryV1(policy, boundary, selected);
 const ceiling = policy.unitLimits.find((row: any) => Object.keys(identity).every(key => row[key] === (selected as any)[key]))?.maxSourceBytes ?? policy.maxSourceBytes;
 const oracle = db.query("select min(?1, ?2) as n").get(ceiling, boundary?.maxSourceBytes ?? Number.MAX_SAFE_INTEGER) as { n: number };
 assert.equal(result.maxSourceBytes, oracle.n, label); assert.equal(result.maxSourceBytes, expected, label);
}
db.close(); console.log(JSON.stringify({ cases: 4, cut, oracle: "sqlite", result: "passed" }));
