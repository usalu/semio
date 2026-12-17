/** 🧷️ Off-screen asks stay put: a guest that answers a body budget with another split of the same rows must not set a refresh loop going. */
import { treeWindowServedRequestsV1, type TreeWindowServedMemoryV1 } from "../../../🪟️tree-windows/🟦️.ts";
import type { TreeWindowsTestKit } from "../🧰️tree-windows-test-kit/🟦️.tsx";

/** 🔁️ Registers the pinned off-screen ask tests. */
export function registerPinnedOffscreenAskTests(kit: TreeWindowsTestKit): void {
  const { describe, expect, it, rowHeightPx } = kit;
  describe("🧷️ an off-screen container keeps its last ask", () => {
    const layout = [["nodes", 16, 0], ["elements", 16, 17], ["load-cases", 2, 34], ["live", 2, 37], ["uls", 2, 40]] as const;
    const measure = (lengths: Record<string, number>): Parameters<typeof treeWindowServedRequestsV1>[0] => layout.map(([key, total, topRows]) => ({
      key, rowExtent: "standard", total, offset: 0, length: lengths[key]!,
      top: topRows * rowHeightPx, height: lengths[key]! * rowHeightPx,
      rows: Array.from({ length: lengths[key]! }, (_, index) => ({ index, top: (topRows + index) * rowHeightPx })),
    }));
    const swapping = (asked: ReturnType<typeof treeWindowServedRequestsV1>["requests"]): Record<string, number> => {
      const rows = Object.fromEntries(asked.map((request) => [request.key, request.rows]));
      return { ...rows, live: rows.uls, uls: rows.live };
    };

    it("settles on one ask when the guest swaps the split of two off-screen containers", () => {
      let lengths: Record<string, number> = { nodes: 16, elements: 16, "load-cases": 2, live: 1, uls: 2 };
      let memory: ReadonlyMap<string, TreeWindowServedMemoryV1> = new Map();
      const asks: string[] = [];
      for (let round = 0; round < 8; round += 1) {
        const served = treeWindowServedRequestsV1(measure(lengths), 24 * rowHeightPx, memory);
        memory = served.memory;
        asks.push(JSON.stringify(served.requests));
        lengths = swapping(served.requests);
      }
      expect(new Set(asks.slice(2)).size).toBe(1);
    });

    it("still follows a container that scrolls into view", () => {
      const lengths = { nodes: 16, elements: 16, "load-cases": 2, live: 1, uls: 1 };
      const first = treeWindowServedRequestsV1(measure(lengths), 24 * rowHeightPx, new Map());
      const scrolled = treeWindowServedRequestsV1(measure(lengths), 60 * rowHeightPx, first.memory);
      expect(scrolled.requests.find((request) => request.key === "uls")!.rows).toBeGreaterThanOrEqual(1);
      expect(scrolled.requests.map((request) => request.key)).toEqual(first.requests.map((request) => request.key));
    });
  });
}
