// @vitest-environment jsdom
/** 🐘️ The outline of a graph of 2,000 nodes and 4,000 wires reads each wire a bounded number of times, keeps one page in the
 * document and still leads to every node; graphlib names the neighbours independently. */

import * as React from "react";
import userEvent from "@testing-library/user-event";
import { cleanup, fireEvent, render, within } from "@testing-library/react";
import { Graph } from "graphlib";
import { afterEach, describe, expect, it } from "vitest";
import { GraphAccessibleOutline, graphOutline, OUTLINE_PAGE, OUTLINE_PORTS, type GraphOutlineLabels } from "../🟦️.tsx";

const labels: GraphOutlineLabels = {
  nodes: "Node list", wires: "Connection list", problems: "Problems", input: "input", output: "output", open: "not connected", value: "value", result: "result", items: "items", more: "more", previous: "Previous entries", next: "Next entries", of: "of", all: "All ports and connections",
  kinds: { node: "node" },
  states: { ok: "ready", queued: "waiting", computing: "computing", error: "error", blocked: "blocked", skipped: "not computed" },
};

const COUNT = 2000;

function fan() {
  const ends: [number, number][] = [];
  for (let i = 1; i < COUNT; i += 1) ends.push([0, i]);
  for (let i = 1; i < COUNT - 1; i += 1) ends.push([i, COUNT - 1]);
  for (let i = 1; i < 4; i += 1) ends.push([i, i + 1]);
  let reads = 0;
  const port = (node: number, name: string) => ({ id: `n${node}@${name}`, label: name });
  const inputs = Array.from({ length: COUNT }, () => [] as string[]);
  const edges = ends.map(([from, to], index) => {
    const name = `${inputs[to]!.length}`;
    inputs[to]!.push(name);
    const edge = { id: `w${index}`, sourcePortId: "out", targetNodeId: `n${to}`, targetPortId: name };
    return Object.defineProperty(edge, "sourceNodeId", { enumerable: true, get: () => ((reads += 1), `n${from}`) }) as typeof edge & { sourceNodeId: string };
  });
  const nodes = Array.from({ length: COUNT }, (_, at) => ({ id: `n${at}`, label: `Node ${at}`, x: 0, y: 0, width: 1, height: 1, inputs: inputs[at]!.map((name) => port(at, name)), outputs: [port(at, "out")] }));
  return { scene: { nodes, edges, viewport: { x: 0, y: 0, zoom: 1 } }, ends, reads: () => reads };
}

afterEach(cleanup);

describe("node graph outline at 2,000 nodes", () => {
  it("reads each wire a bounded number of times and names the same neighbours as graphlib", () => {
    const { scene, ends, reads } = fan();
    const outline = graphOutline(scene);
    expect(reads()).toBeLessThanOrEqual(4 * ends.length);
    const oracle = new Graph();
    for (const [from, to] of ends) oracle.setEdge(`Node ${from}`, `Node ${to}`);
    for (const at of [0, 1, 4, COUNT - 1]) {
      const peers = (direction: "in" | "out") => outline.nodes[at]!.ports.filter((port) => port.direction === direction).flatMap((port) => port.peers.map((peer) => peer.split(" · ")[0]!)).sort();
      expect(peers("in")).toEqual((oracle.predecessors(`Node ${at}`) ?? []).sort());
      expect(peers("out")).toEqual((oracle.successors(`Node ${at}`) ?? []).sort());
    }
  });

  it("keeps one page in the document and reaches every node", () => {
    const { scene } = fan();
    const { container, getByRole, rerender } = render(<GraphAccessibleOutline scene={scene} labels={labels} onFocusNode={() => {}} />);
    const shown = () => [...container.querySelectorAll("[data-graph-outline-node]")].map((item) => item.getAttribute("data-graph-outline-node"));
    expect(shown().length).toBe(OUTLINE_PAGE);
    expect(container.querySelectorAll("li").length).toBeLessThanOrEqual(OUTLINE_PAGE * (OUTLINE_PORTS + 4));
    expect(container.querySelector("[data-graph-outline-node]")!.getAttribute("aria-setsize")).toBe(String(COUNT));
    fireEvent.click(getByRole("button", { name: "All ports and connections: Node 0" }));
    expect(container.querySelector("[data-graph-outline-node=n0]")!.textContent).toContain(`Node ${COUNT - 1} · 0`);
    fireEvent.click(container.querySelector("[data-graph-outline-pager] button:last-child")!);
    expect(shown()[0]).toBe(`n${OUTLINE_PAGE}`);
    rerender(<GraphAccessibleOutline scene={{ ...scene, selection: [`n${COUNT - 1}`] }} labels={labels} onFocusNode={() => {}} />);
    expect(shown().at(-1)).toBe(`n${COUNT - 1}`);
    expect(container.querySelector(`[data-graph-outline-node=n${COUNT - 1}] > button`)!.getAttribute("aria-pressed")).toBe("true");
  });

  it("renders again only the rows an edit or a selection touched", () => {
    let reads = 0;
    const counted: GraphOutlineLabels = { ...labels, kinds: new Proxy(labels.kinds, { get: (kinds, key) => ((reads += 1), Reflect.get(kinds, key) as string) }) };
    const { scene } = fan();
    const view = (next: typeof scene & { selection?: string[] }) => <GraphAccessibleOutline scene={next} labels={counted} onFocusNode={() => {}} />;
    const { rerender, container } = render(view(scene));
    const perRow = reads / OUTLINE_PAGE;
    expect(Number.isInteger(perRow) && perRow > 0).toBe(true);
    const renders = (next: Parameters<typeof view>[0]) => {
      reads = 0;
      rerender(view(next));
      return reads / perRow;
    };
    expect(renders(fan().scene)).toBe(0);
    expect(renders({ ...scene, selection: ["n3"] })).toBe(1);
    expect(renders({ ...scene, selection: ["n7"] })).toBe(2);
    expect(container.querySelector("[data-graph-outline-node=n7] > button")!.getAttribute("aria-pressed")).toBe("true");
  });
});

// Paging scenario: a keyboard user can reach every connection page and retain focus at either boundary.
it("pages connections with the keyboard while retaining focus at both boundaries", async () => {
  const user = userEvent.setup();
  const { scene } = fan();
  const { container } = render(<GraphAccessibleOutline scene={{ ...scene, nodes: [], edges: scene.edges.slice(0, OUTLINE_PAGE + 1) }} labels={labels} onFocusNode={() => {}} />);
  const pager = container.querySelector("[data-graph-outline-pager]") as HTMLElement;
  const previous = within(pager).getByRole("button", { name: labels.previous });
  const next = within(pager).getByRole("button", { name: labels.next });
  await user.tab();
  expect(document.activeElement).toBe(previous);
  await user.tab();
  expect(document.activeElement).toBe(next);
  await user.keyboard("{Enter}");
  expect(document.activeElement).toBe(next);
  expect(next.getAttribute("aria-disabled")).toBe("true");
  expect(pager.textContent).toContain("51–51 of 51");
  await user.keyboard("{Enter}");
  expect(pager.textContent).toContain("51–51 of 51");
  await user.tab({ shift: true });
  await user.keyboard("{Enter}");
  expect(document.activeElement).toBe(previous);
  expect(previous.getAttribute("aria-disabled")).toBe("true");
  expect(pager.textContent).toContain("1–50 of 51");
});
