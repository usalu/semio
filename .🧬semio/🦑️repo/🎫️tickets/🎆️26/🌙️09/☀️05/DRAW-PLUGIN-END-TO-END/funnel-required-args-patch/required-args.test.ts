import { expect, test } from "bun:test";
import { missingRequiredArgumentsV1 } from "./requiredArgs.ts";

const arg = (id: string, required: boolean, fallback?: unknown) => ({ id, required, ...(fallback === undefined ? {} : { default: fallback }) });

test("reports declared required arguments with no default that a dispatch omits", () => {
  const moveLayer = { args: [arg("layerId", true), arg("targetId", true), arg("dropPosition", true, "after")] };
  expect(missingRequiredArgumentsV1(moveLayer, { targetId: "t" })).toEqual(["layerId"]);
  expect(missingRequiredArgumentsV1(moveLayer, { layerId: "a", targetId: "t" })).toEqual([]);
  expect(missingRequiredArgumentsV1(moveLayer, undefined)).toEqual(["layerId", "targetId"]);
  expect(missingRequiredArgumentsV1(moveLayer, null)).toEqual(["layerId", "targetId"]);
});

test("an argument the guest bridge fills (a declared default) or that is optional is never required of the dispatch", () => {
  const addLayer = { args: [arg("kind", true, "path")] };
  expect(missingRequiredArgumentsV1(addLayer, {})).toEqual([]);
  const dropOnLayerTree = { args: [arg("layerId", false), arg("kind", false), arg("targetId", true)] };
  expect(missingRequiredArgumentsV1(dropOnLayerTree, { kind: "shape:rect", targetId: "t" })).toEqual([]);
  expect(missingRequiredArgumentsV1(dropOnLayerTree, { layerId: "a", targetId: "t" })).toEqual([]);
  expect(missingRequiredArgumentsV1(dropOnLayerTree, { kind: "shape:rect" })).toEqual(["targetId"]);
});

test("a definition without arguments, or no definition, requires nothing", () => {
  expect(missingRequiredArgumentsV1({}, { anything: 1 })).toEqual([]);
  expect(missingRequiredArgumentsV1(null, {})).toEqual([]);
  expect(missingRequiredArgumentsV1({ args: null }, {})).toEqual([]);
});
