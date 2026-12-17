/** 🧹️ Retires the completed Run 25 component lane through its existing custody checks. */
import { lstatSync, readFileSync, realpathSync, statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const checkout = process.cwd();
const state = resolve(checkout, ".cache/b/r/m/vl");
const partition = resolve(state, "c/r");
if (process.env.SEMIO_MACHINE_STATE_DIRECTORY !== state || process.env.SEMIO_RUST_PARTITION_DIRECTORY !== partition) throw Error("The owned Layout compiler placement is required");

const store = resolve(partition, "m/u");
const id = "p39be84";
const lane = resolve(store, "l", id);
if (realpathSync(store) !== store || realpathSync(lane) !== lane || lstatSync(lane).dev !== lstatSync(store).dev) throw Error("The original component lane is required");

const namespace = resolve(checkout, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { readLaneV1 } = await import(pathToFileURL(resolve(namespace, "🟦️.ts")).href);
const { removeIdleLaneV1 } = await import(pathToFileURL(resolve(namespace, "🏊️pool/🟦️.ts")).href);
const record = readLaneV1(store, id);
const input = JSON.parse(readFileSync(resolve(lane, "semio-snapshot-root.json"), "utf8"));
if (record?.agent !== "01a27fb9-fbb5-71a3-8650-99c2d67f0c18" || record.usedMs !== 1797495999963 || record.origin !== "2494c689564a9af9310c32f37a6d20506847a835fd2663a4da45d0652d94474b" || record.crates?.join() !== "semio-hub-layout-component" || input.root !== resolve(process.env.HOME!, ".lv/o/3f08/c/04e613abca8e")) throw Error("The completed Run 25 lane identity changed");

const available = () => {
  const sample = statfsSync(store);
  return sample.bavail * sample.bsize;
};
const before = available();
const removed = removeIdleLaneV1(store, id, Date.now(), (event, facts) => console.error(event, facts), error => console.error(error));
console.log(JSON.stringify({ id, removed, availableBefore: before, availableAfter: available() }));
if (!removed) process.exitCode = 1;
