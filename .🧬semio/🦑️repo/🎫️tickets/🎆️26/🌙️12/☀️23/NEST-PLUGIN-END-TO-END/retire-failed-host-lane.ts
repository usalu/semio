import {readFileSync} from "node:fs";
import {join, resolve} from "node:path";

const root = "/Volumes/SemioBuild/state/b/r/m/u";
const lane = process.argv[2] ?? "p8e2f2";
const owned = new Map([
  ["p8e2f2", "semio-plugin-host-configuration"],
  ["p9e7b1", "semio-s-artifact-nest-2d"],
  ["p64ab4", "semio-s-artifact-nest-2d"],
]);
const crate = owned.get(lane);
if (!crate) throw Error("The requested lane has no failed Nest run recorded here");
const owner = JSON.parse(readFileSync(join(root, "l", lane, "lane.json"), "utf8"));
if (owner.id !== lane || owner.workspace !== "3f08bbea4d32" || owner.flavour !== "prototype"
    || owner.crates.length !== 1 || owner.crates[0] !== crate)
  throw Error("The superseded native lane has a different owner");
const {selectedLaneV1} = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected/🟦️.ts"));
const plan = selectedLaneV1(root, lane, false);
console.log(plan);
if (plan.status === "eligible" && !process.argv.includes("--dry-run")) console.log(selectedLaneV1(root, lane, true));
