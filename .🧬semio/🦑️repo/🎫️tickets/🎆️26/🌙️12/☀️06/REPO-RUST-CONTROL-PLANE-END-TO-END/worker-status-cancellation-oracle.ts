import {strict as assert} from "node:assert";
import {readFileSync} from "node:fs";
import graphlib from "graphlib";

const policies: {cancelAt: string; actions: string[]; placed: boolean}[] = JSON.parse(readFileSync(process.argv[2]!, "utf8"));
const graph = new graphlib.Graph();
graph.setPath(["start", "compile", "sign", "proof", "place", "bootstrap", "kickstart", "answer", "success"]);
graph.setPath(["kickstart", "poll", "retry"]);
const cutoffs: Record<string, string> = {"during-sign": "sign", "during-silence": "poll", "with-fresh-identity": "answer"};
assert.deepEqual(policies.map(row => row.cancelAt).sort(), Object.keys(cutoffs).sort());
for (const policy of policies) {
  const cutoff = cutoffs[policy.cancelAt]!;
  const cancelled = graphlib.json.read(graphlib.json.write(graph));
  for (const edge of cancelled.outEdges(cutoff) ?? []) cancelled.removeEdge(edge);
  const expected = graphlib.alg.dijkstra(cancelled, "start");
  if (cutoff === "poll") cancelled.removeEdge("kickstart", "answer");
  assert.equal(graphlib.alg.dijkstra(cancelled, "start").success!.distance, Infinity);
  const events: string[] = [];
  for (let cursor = cutoff; cursor !== "start"; cursor = expected[cursor]!.predecessor!) events.unshift(cursor);
  assert.deepEqual({actions: policy.actions, placed: policy.placed}, {actions: events, placed: events.includes("place")});
  console.log(`${policy.cancelAt}: ${events.length} effects, success unreachable after cutoff`);
}
