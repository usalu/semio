/** 🧰 Retires the settled Layout descriptor lane containing the observed stale fingerprint. */
import { lstatSync, readFileSync, realpathSync, statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const checkout = process.cwd();
const state = resolve(checkout, ".cache/b/r/m/vl");
const rust = resolve(state, "rust-substrate/compiler-volume/r");
if (process.env.SEMIO_MACHINE_STATE_DIRECTORY !== state || process.env.SEMIO_RUST_PARTITION_DIRECTORY !== rust) throw Error("The recorded Layout compiler placement is required");

const store = resolve(rust, "m/u");
const id = "q7134ea";
const lane = resolve(store, "l", id);
if (realpathSync(store) !== store || realpathSync(lane) !== lane || lstatSync(lane).dev !== lstatSync(store).dev) throw Error("The original physical descriptor lane is required");

const build = resolve(lane, "prototype/build/semio-framework-replication-frames/d395b290cd618a7b");
const fingerprint = readFileSync(resolve(build, "fingerprint/dep-lib-semio_framework_replication_frames"));
if (!fingerprint.includes("/d59e8cc0ffa9/")) throw Error("The observed stale descriptor fingerprint changed");

const route = resolve(checkout, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { readLaneV1 } = await import(pathToFileURL(resolve(route, "🟦️.ts")).href);
const { removeIdleLaneV1 } = await import(pathToFileURL(resolve(route, "🏊️pool/🟦️.ts")).href);
const laneRecord = readLaneV1(store, id);
const product = JSON.parse(readFileSync(resolve(lane, "product.json"), "utf8"));
if (laneRecord?.agent !== "01a27fb9-fbb5-71a3-8650-99c2d67f0c18" || laneRecord.usedMs !== 1797483535011 || laneRecord.crates?.join() !== "semio-plugin-describe" || product.key !== "7134ea2b4cb5163edc31ae7c93ed7b6d48b9fe06bb7bbb8e334847e8570d2f59") throw Error("The completed descriptor lane record changed");

const free = () => {
  const stat = statfsSync(store);
  return stat.bavail * stat.bsize;
};
const before = free();
const removed = removeIdleLaneV1(store, id, Date.now(), (event, facts) => console.error(event, facts), error => console.error(error));
console.log(JSON.stringify({ id, removed, availableBefore: before, availableAfter: free() }));
if (!removed) process.exitCode = 1;
