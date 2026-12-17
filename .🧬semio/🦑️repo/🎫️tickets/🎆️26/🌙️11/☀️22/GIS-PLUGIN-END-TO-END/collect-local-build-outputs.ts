import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [owner, action, section] = process.argv.slice(2);
const { realFleetCollectorsV1 } = await import(pathToFileURL(resolve(owner)).href);
if (action !== "estimate" && action !== "reclaim") throw new Error("Specify estimate or reclaim");
if (!["build-outputs", "implementation", "leaked-processes"].includes(section)) throw new Error("Specify a local collector");

const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());
const collectors = realFleetCollectorsV1({ root: process.cwd(), environment: process.env });
const result = await collectors[section]({
  dryRun: action === "estimate", signal: stop.signal, advance: () => {}, report: line => console.log(line),
});
console.log(JSON.stringify({ section, action, bytes: result.bytes, refusal: result.refusal,
  kept: result.kept, items: result.items?.slice(0, 15) }));
