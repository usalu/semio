import { homedir, tmpdir } from "node:os";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [owner, mode] = process.argv.slice(2);
if (mode !== "estimate" && mode !== "collect") throw new Error("Specify estimate or collect.");
const { realDiskWritersV1 } = await import(pathToFileURL(resolve(owner)).href);
const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());
const writers = realDiskWritersV1({
  workspace: process.cwd(), home: homedir(), tmp: tmpdir(), uid: process.getuid?.() ?? 0,
  environment: process.env, dryRun: mode === "estimate", language: "en",
});
const result = [];
for (const writer of writers.filter(row => ["replica-lost", "run-records", "footprint-logs", "read-verdicts"].includes(row.row.id))) {
  stop.signal.throwIfAborted();
  if (writer.collect) result.push({ id: writer.row.id, bytes: await writer.collect({ needBytes: 0, signal: stop.signal }) });
}
console.log(JSON.stringify({ mode, result }));
