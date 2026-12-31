import { expect, test } from "bun:test";
import { binary64 } from "@semio-tech/framework/value/ieee754";
import fixture from "../✅️validation/🧪️.json";
import { parseDrawingArtifact } from "../🟦️.ts";
import { DRAWING_VECTOR_SOURCE } from "./🟦️.ts";

function words(value: unknown, assets = false): unknown {
  if (typeof value === "number") return assets ? value : binary64(value);
  if (Array.isArray(value)) return value.map(v => words(v, assets));
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([key,v]) => [key, words(v, assets || key === "assets")]));
  return value;
}

test("gradient stops remain available while pattern fills have none", () => {
  const owned = parseDrawingArtifact(words(structuredClone(fixture.base)));
  const source = { value: owned, identity: {}, projection: {} };
  const grant = { maximumItems: 8, maximumCopyBytes: 8192, maximumCapacityBytes: 0, maximumReleaseBytes: 0, maximumDepth: 4 };
  const root = DRAWING_VECTOR_SOURCE.read(source, grant).graph!.root(0)!;
  const paint = root.child(0)!.descriptor().paint;
  expect(paint.stopCount()).toBe(2);
  expect(paint.stop(0)?.offset).toBe(0);
  const layer = owned.layers[0]!;
  if (layer.kind !== "group") throw Error("fixture group absent");
  const path = layer.children[0]!;
  path.attributes.fill = { kind: "pattern", asset: "pixel", width: binary64(1), height: binary64(1), transform: [binary64(1),binary64(0),binary64(0),binary64(1),binary64(0),binary64(0)] };
  expect(paint.stopCount()).toBe(0);
  expect(paint.stop(0)).toBeUndefined();
});
