import { expect, test } from "bun:test";
import topology from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.cjs";
import cone from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cone.json";
import { decodePayload } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";

test("the B-rep renderer and topology admission share the wire byte boundary", () => {
  const end = topology.MAX_BREP_TOPOLOGY_BYTES;
  const text = JSON.stringify(cone).padEnd(end, " ");
  const bytes = new TextEncoder();
  expect(bytes.encode(text).length).toBe(end);
  expect(topology.admitTopology(text).topologyAdmitted).toBe(true);
  expect(decodePayload(bytes.encode(text)).edges.length).toBeGreaterThan(0);
  expect(() => topology.admitTopology(text + " ")).toThrow("size");
  expect(() => decodePayload(bytes.encode(text + " "))).toThrow("BRep payload exceeds byte limit");
});
