import {expect, test} from "bun:test";
import {Box3, BoxGeometry, Vector3} from "three";
import {decodePayload} from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";
import cube from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";
import fixture from "./source-display-fixture.json";
import {displayAnchors} from "./source-display-draft.ts";

test("unverified source never inherits topology proof while a separate topology-only anchor keeps its own proof", () => {
  const payload = decodePayload(new TextEncoder().encode(JSON.stringify(cube)));
  expect(payload.box).toEqual(fixture.topologyBox);
  const geometry = new BoxGeometry(...fixture.nativeBox as [number, number, number]);
  const bounds = new Box3().setFromBufferAttribute(geometry.getAttribute("position"));
  const size = bounds.getSize(new Vector3());
  expect(size.x * size.y * size.z).toBe(fixture.sourceVolume);
  expect(payload.box!.reduce((a,b) => a*b,1)).toBe(fixture.topologyVolume);
  const anchors = [{path: fixture.sourcePart, payload}, {path: fixture.independentPart, payload}];
  const selected = displayAnchors(anchors, true, [{path: fixture.sourcePart, sourceBytes: Uint8Array.of(1)}, {path: fixture.independentPart}]);
  expect(selected[0]!.payload.version).toBe(1);
  expect(selected[0]!.payload.box).toBeUndefined();
  expect(decodePayload(new TextEncoder().encode(JSON.stringify(selected[0]!.payload)))).toEqual(selected[0]!.payload);
  expect(selected[0]!.payload.edges.map(x => [x.id,x.curve,x.layer])).toEqual(payload.edges.map(x => [x.id,x.curve,x.layer]));
  expect(selected[1]!.payload).toBe(payload);
  expect(payload.box).toEqual(fixture.topologyBox);
  expect(displayAnchors([anchors[0]!],true,[])[0]!.payload.box).toBeUndefined();
  geometry.dispose();
});
