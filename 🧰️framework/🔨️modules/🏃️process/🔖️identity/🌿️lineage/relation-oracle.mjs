import { strictEqual } from "node:assert";
import { readFileSync } from "node:fs";
import graphlib from "graphlib";

const {processes, edges} = JSON.parse(readFileSync(new URL("./relations.json", import.meta.url), "utf8"));
const directed = new graphlib.Graph({directed: true});
for (const [pid, row] of processes.entries()) {
    if (row === null) continue;
    directed.setNode(String(pid));
    if (row.parent > 0) directed.setEdge(String(pid), String(row.parent));
}

function descends(leaf, root) {
    for (const id of graphlib.alg.preorder(directed, String(leaf))) {
        const process = processes[Number(id)];
        if (process === undefined) return null;
        if (Number(id) === root) return true;
        if (process.start < processes[root].start) return false;
    }
    return false;
}

for (const [first, second, want] of edges) {
    const inside = descends(first, second);
    const contains = descends(second, first);
    const relation = first === second ? "same" : inside === true ? "inside" : contains === true ? "contains"
        : inside === null || contains === null ? null : "disjoint";
    strictEqual(relation, want, [first, second].join(" to "));
}
