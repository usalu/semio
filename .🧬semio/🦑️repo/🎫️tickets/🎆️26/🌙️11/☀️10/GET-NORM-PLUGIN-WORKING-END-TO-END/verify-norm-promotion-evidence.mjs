#!/usr/bin/env repo
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const ids = ["din4108", "din16798", "din18599", ...Array.from({ length: 10 }, (_, i) => "en199" + i), "iso16757", "vdi3805"];
const components = ["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"];
const jsonLines = text => text.split("\n").filter(line => line.startsWith("{")).map(line => JSON.parse(line));
const requireLine = (text, line) => { if (!text.split(/\r?\n/).includes(line)) throw Error("Missing evidence: " + line); };

/** 🛂 Validates the recorded full replay before a caller attempts a fresh authenticated stage. */
export function verifyEvidence({ source, profile, digest, coordinator, play, delivery, server, routes, panes, joint }) {
  if (!/^(release|prototype)$/.test(profile) || !/^[a-f0-9]{64}$/.test(digest)) throw Error("Invalid profile or source digest");
  requireLine(coordinator, "Starting full-play from " + source);
  requireLine(coordinator, "full-play exit 0");
  if (!play.trimEnd().endsWith("[verification] full-play exit=0")) throw Error("No completed full-play verdict");
  requireLine(server, "Standards replay uses " + profile + " components " + components.join(",") + " from snapshot " + digest);
  const deliveries = jsonLines(delivery).filter(row => row.component);
  if (deliveries.length !== components.length || components.some(id => deliveries.filter(row => row.component === id).length !== 1)) throw Error("The replay lacks the five distinct deliveries");
  for (const delivery of deliveries) {
    if (!/^[a-f0-9]{64}$/.test(delivery.componentDigest) || !delivery.served || Object.values(delivery.served).some(hash => !/^[a-f0-9]{64}$/.test(hash)) || Object.keys(delivery.served).filter(name => name.endsWith(".core.wasm")).length !== 1) throw Error("Invalid component delivery");
  }
  const rows = jsonLines(routes);
  if (rows.length !== ids.length || ids.some(id => rows.filter(row => row.id === id).length !== 1)) throw Error("Expected 15 distinct route rows");
  for (const row of rows) {
    if (row.error || row.shell?.shellReady !== row.id || !(row.draw?.vertices > 0) || !(row.draw?.width > 0) || !(row.draw?.height > 0) || !Array.isArray(row.faults) || row.faults.length || !Array.isArray(row.failedRequests) || row.failedRequests.length) throw Error("Failed route: " + row.id);
  }
  if (!/^\s*15 passed \(/m.test(panes) || ids.some(id => !new RegExp("boots .*\\(" + id + "\\)").test(panes))) throw Error("Missing pane success for every route");
  const results = jsonLines(joint);
  if (results.length !== 1 || results[0].check !== "en1992-4.interaction.anc-1" || !(results[0].before > 100) || !(results[0].after <= 100) || results[0].undo !== results[0].before || !["initial", "after", "undo"].every(key => results[0].geometry?.[key]?.vertices > 0)) throw Error("Missing successful joint remedy and undo");
  return deliveries;
}

async function main() {
  const [run, profile, source, digest, coordinatorName = run + "-coordinator.log"] = process.argv.slice(2);
  if (!/^[a-z0-9-]{1,72}$/.test(run ?? "") || !/^[a-z0-9-]{1,90}\.log$/.test(coordinatorName) || resolve(source ?? "") !== join(root, ".cache/s", (source ?? "").split("/").at(-1))) throw Error("Usage: repo verify-norm-promotion-evidence.mjs RUN PROFILE MANAGED_SOURCE SOURCE_DIGEST [COORDINATOR.log]");
  const read = suffix => readFile(join(generated, run + suffix), "utf8");
  const [coordinator, play, delivery, server, routes, panes, joint] = await Promise.all([readFile(join(generated, coordinatorName), "utf8"), read("-full-play.log"), read("-full-play-delivery.log"), read("-full-play-server.log"), read("-full-play-routes.jsonl"), read("-full-play-panes.log"), read("-full-play-joint-remedy.log")]);
  console.log(JSON.stringify({ source, profile, digest, deliveries: verifyEvidence({ source, profile, digest, coordinator, play, delivery, server, routes, panes, joint }) }));
}

if (process.argv[2] === "--self-test") {
  const source = "/managed/source", profile = "release", digest = "a".repeat(64);
  const fixture = { source, profile, digest, coordinator: "Starting full-play from " + source + "\nfull-play exit 0", play: "[verification] full-play exit=0\n", delivery: components.map(component => JSON.stringify({ component, componentDigest: digest, served: { "file.core.wasm": digest } })).join("\n"), server: "Standards replay uses " + profile + " components " + components.join(",") + " from snapshot " + digest, routes: ids.map(id => JSON.stringify({ id, shell: { shellReady: id }, draw: { vertices: 1, width: 1, height: 1 }, faults: [], failedRequests: [] })).join("\n"), panes: ids.map(id => "boots example (" + id + ")").join("\n") + "\n15 passed (1m)", joint: JSON.stringify({ check: "en1992-4.interaction.anc-1", before: 101, after: 99, undo: 101, geometry: { initial: { vertices: 1 }, after: { vertices: 1 }, undo: { vertices: 1 } } }) };
  assert.equal(verifyEvidence(fixture).length, 5);
  for (const [field, value] of [["coordinator", "full-play exit 0"], ["play", fixture.play.replace("exit=0", "exit=1")], ["delivery", ""], ["server", fixture.server.replace("release", "prototype")], ["routes", fixture.routes.replace('"vertices":1', '"vertices":0')], ["routes", fixture.routes + "\n" + fixture.routes.split("\n")[0]], ["panes", fixture.panes.replace("15 passed", "14 passed")], ["joint", fixture.joint.replace('"undo":101', '"undo":99')]]) assert.throws(() => verifyEvidence({ ...fixture, [field]: value }));
  console.log("Evidence gate mock tests passed");
} else if (import.meta.main) main().catch(error => { console.error(error); process.exitCode = 1; });
