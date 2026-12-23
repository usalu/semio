// 🧮️ Independent oracle: a shadow copy fed only by a dirty list equals the domains of a backtracking search.
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🧮️changed/🔣️.json";

const { freeNodes, cycleNodes, restartAfterBacktracks, maximumAttempts } = fixture;
const nodes = freeNodes + cycleNodes;
const neighbours = (node: number) => (node < freeNodes ? [] : [1, cycleNodes - 1].map((step) => freeNodes + ((node - freeNodes + step) % cycleNodes)));

for (const row of fixture.cases) {
  test(row.name, () => {
    const domains: number[] = Array(nodes).fill(-1);
    const shadow: number[] = Array(nodes).fill(-1);
    const dirty = new Set<number>();
    let unit = 0;
    let restored = false;
    let backtracks = 0;
    const drain = () => {
      for (const node of dirty) {
        restored ||= shadow[node]! >= 0 && domains[node]! > shadow[node]!;
        shadow[node] = domains[node]!;
      }
      dirty.clear();
      for (let node = 0; node < nodes; node++) expect(shadow[node]).toBe(domains[node]!);
    };
    const set = (node: number, mask: number) => {
      domains[node] = mask;
      dirty.add(node);
      if (++unit % row.unitsPerTick === 0) drain();
    };
    const propagate = (start: number): boolean => {
      for (const queue = [start]; queue.length; ) {
        const source = queue.shift()!;
        for (const target of neighbours(source)) {
          const allowed = ((domains[source]! & 1) << 1) | ((domains[source]! & 2) >> 1);
          const next = domains[target]! & allowed;
          if (next === domains[target]) continue;
          set(target, next);
          if (!next) return false;
          queue.push(target);
        }
      }
      return true;
    };
    const search = (limit: number): "exhausted" | "restart" => {
      const open = domains.findIndex((mask, node) => mask === 3 && (!row.scope || row.scope.includes(node)));
      if (open < 0) return "exhausted";
      for (const choice of [1, 2]) {
        const before = [...domains];
        set(open, choice);
        if (propagate(open) && search(limit) === "restart") return "restart";
        before.forEach((mask, node) => mask !== domains[node] && set(node, mask));
        if (++backtracks >= limit) return "restart";
      }
      return "exhausted";
    };
    let attempts = 0;
    do {
      attempts += 1;
      for (let node = 0; node < nodes; node++) set(node, 3);
      backtracks = 0;
    } while (search(restartAfterBacktracks) === "restart" && attempts < maximumAttempts);
    drain();
    expect(attempts).toBeGreaterThan(1);
    if (row.unitsPerTick === 1) expect(restored).toBe(true);
  });
}
