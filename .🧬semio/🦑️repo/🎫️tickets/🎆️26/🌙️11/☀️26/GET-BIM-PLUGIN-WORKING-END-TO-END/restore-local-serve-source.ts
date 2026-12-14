import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { evidence } from "./serve-journal-tail-probe.ts";

const store = "/Volumes/semio-store/v1";
const recovered = joinTicket("🗑️generated", "xl", "tree");
const dispatch = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📜️script.ts";
const prefix = path.join(path.dirname(dispatch), "🛰️serve");
const command = path.join(prefix, "⌨️command", "🟦️.ts");

if (evidence.prefixRows.length !== 0 || Date.now() - Date.parse(evidence.checkedAt) > 5000) {
  throw Error("Serve journal coverage is no longer current");
}
const fence = JSON.parse(fs.readFileSync(path.join(store, "origins", "g1-m15", "retired.json"), "utf8"));
if (fence.by !== "g1-server" || !fence.reason.startsWith("stale-base-write:")) {
  throw Error("Local publisher retirement changed");
}
const imported = fs.readFileSync(dispatch, "utf8");
if (!imported.includes('import("./🛰️serve/⌨️command/🟦️.ts")') || !imported.includes("runServeCommandV1")) {
  throw Error("Live serve dispatch changed");
}
const captures = fs.readFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/serve-snapshot-evidence.jsonl", "utf8").trim().split("\n").map(line => JSON.parse(line));
if (captures.length !== 2 || JSON.stringify(captures[0].cluster) !== JSON.stringify(captures[1].cluster)) {
  throw Error("Coordinator snapshots disagree");
}
const group = captures[0].cluster;
if (group.length !== 9 || !group.some(row => row.key === command && row.entry.sha256 === "64da15a9276c4c92d3d3cb2c2f13fe18fdb73f3f1f031a604e66d277913a90aa")) {
  throw Error("Unexpected recovered source set");
}

for (const { key, entry } of group) {
  const relative = path.relative(prefix, key);
  if (!relative || relative.startsWith(".." + path.sep) || relative === ".." || path.isAbsolute(relative)
      || entry.operation !== "put" || entry.executable || fs.lstatSync(key, { throwIfNoEntry: false })) {
    throw Error("Refusing to replace existing or unreviewed source: " + key);
  }
  const bytes = fs.readFileSync(path.join(recovered, key));
  if (bytes.length !== entry.bytes || createHash("sha256").update(bytes).digest("hex") !== entry.sha256) {
    throw Error("Recovered source digest changed: " + key);
  }
}
const publishedLast = group.filter(row => row.key !== command).concat(group.filter(row => row.key === command));
for (const { key } of publishedLast) {
  fs.mkdirSync(path.dirname(key), { recursive: true });
  for (let parent = path.dirname(key); parent.startsWith(prefix); parent = path.dirname(parent)) {
    if (!fs.lstatSync(parent).isDirectory()) throw Error("Serve source parent is not a real directory: " + parent);
  }
  fs.copyFileSync(path.join(recovered, key), key, fs.constants.COPYFILE_EXCL);
}
for (const { key, entry } of group) {
  const stat = fs.lstatSync(key);
  if (!stat.isFile() || stat.size !== entry.bytes ||
      createHash("sha256").update(fs.readFileSync(key)).digest("hex") !== entry.sha256) {
    throw Error("Local restored source changed: " + key);
  }
}
console.log(JSON.stringify({ restored: group.length, bytes: 70850, command, publisherRetirementPreserved: true }));

function joinTicket(...parts: string[]) {
  return path.join(import.meta.dir, ...parts);
}
