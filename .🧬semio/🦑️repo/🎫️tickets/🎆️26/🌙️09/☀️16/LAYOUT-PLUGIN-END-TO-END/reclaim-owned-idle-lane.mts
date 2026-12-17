/** 🧹️ Retires completed Layout prerequisite lanes through the repository collector. */
import { lstatSync, realpathSync, statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const checkout = process.cwd();
const state = resolve(checkout, ".cache/b/r/m/vl");
if (resolve(process.env.SEMIO_MACHINE_STATE_DIRECTORY ?? checkout) !== state) throw Error("The Layout verification state is required");
const store = resolve(state, "b/r/m/u");
if (realpathSync(store) !== store) throw Error("The original private Cargo store is required");
const candidates = new Map([
  ["q066608", { usedMs: 1797465023294, crate: "semio-plugin-describe" }],
  ["q4caf9e", { usedMs: 1797463568808, crate: "semio-native-transpile" }],
  ["q7f91b3", { usedMs: 1797466815511, crate: "semio-plugin-describe" }],
]);
const id = process.argv[2];
const expected = candidates.get(id);
if (!expected) throw Error("A completed Layout prerequisite lane is required");
const lane = resolve(store, "l", id);
if (realpathSync(lane) !== lane || lstatSync(lane).dev !== lstatSync(store).dev) throw Error("The original idle lane is required");

const route = resolve(checkout, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { readLaneV1 } = await import(pathToFileURL(resolve(route, "🟦️.ts")).href);
const { removeIdleLaneV1 } = await import(pathToFileURL(resolve(route, "🏊️pool/🟦️.ts")).href);
const record = readLaneV1(store, id);
if (record?.agent !== "01a27fb9-fbb5-71a3-8650-99c2d67f0c18" || record.usedMs !== expected.usedMs || record.crates?.join() !== expected.crate) throw Error("The completed prerequisite lane record changed");

const freeBytes = () => {
  const stat = statfsSync(store);
  return stat.bavail * stat.bsize;
};
const before = freeBytes();
const removed = removeIdleLaneV1(store, id, Date.now(), (event, facts) => console.error(event, facts), error => console.error(error));
console.log(JSON.stringify({ id, removed, availableBefore: before, availableAfter: freeBytes() }));
if (!removed) process.exitCode = 1;
