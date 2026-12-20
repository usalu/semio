import { lstatSync, readFileSync, statfsSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { shedIdleLanesForHeadroomV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";

const directory = join(homedir(), ".l", "3f08", "x", "p-16c1dec9");
const image = join(directory, "m");
const units = join(image, "u");
const metadata = JSON.parse(readFileSync(join(directory, "image.json"), "utf8"));
if (process.platform !== "darwin" || metadata.filesystemBytes !== 12348030976 || lstatSync(directory).dev === lstatSync(image).dev || lstatSync(image).dev !== lstatSync(units).dev || !lstatSync(units).isDirectory()) throw new Error("Exact mounted compiler unit-cache image required");

const freeBytes = () => {
  const stat = statfsSync(image);
  if (stat.blocks * stat.bsize !== metadata.filesystemBytes) throw new Error("Compiler image changed");
  return stat.bavail * stat.bsize;
};
const signal = new AbortController();
for (const name of ["SIGINT", "SIGTERM"] as const) process.once(name, () => signal.abort());
const before = freeBytes();
const missingBytes = Math.max(0, 4.875 * 2 ** 30 - before);
const lanes = await shedIdleLanesForHeadroomV1(units, { missingBytes, freeBytes, signal: signal.signal }, Date.now(), (event, details) => console.log(JSON.stringify({ event, details })));
console.log(JSON.stringify({ before, after: freeBytes(), lanes }));
