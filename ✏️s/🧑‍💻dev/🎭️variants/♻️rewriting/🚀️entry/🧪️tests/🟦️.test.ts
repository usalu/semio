import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createPuzzleBoardSession, PUZZLE_BOARD_SESSION_FACTORIES } from "@semio-tech/puzzle-2d";
import { resolveAppSurfaceSessionFactory } from "@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader";
import fixture from "./🔣️.json";
import { REWRITING_BOARD_SESSION_FACTORIES } from "../🧩️board.ts";
test("Rewriting registers the board engine for both app roles", () => {
  const valid = new Ajv().compile({type:"object",required:["pluginId","apps","kind","puzzleApps"],properties:{pluginId:{type:"string"},apps:{type:"array",minItems:2,uniqueItems:true},kind:{const:"board-2d"},puzzleApps:{type:"array",minItems:4,uniqueItems:true,items:{type:"string"}}}});
  expect(valid(fixture)).toBe(true);
  expect(REWRITING_BOARD_SESSION_FACTORIES.map(({kind,pluginId,appId}) => ({kind,pluginId,appId}))).toEqual(fixture.apps.map(appId => ({kind:fixture.kind,pluginId:fixture.pluginId,appId})));
  for (const appId of fixture.puzzleApps) {
    const puzzle = resolveAppSurfaceSessionFactory(PUZZLE_BOARD_SESSION_FACTORIES, {pluginId:"puzzle", appId, instanceId:1});
    expect(puzzle?.create).toBe(createPuzzleBoardSession);
  }
  for (const appId of fixture.apps) {
    const rewriting = resolveAppSurfaceSessionFactory(REWRITING_BOARD_SESSION_FACTORIES, {pluginId:fixture.pluginId, appId, instanceId:1});
    expect(rewriting?.create).toBe(createPuzzleBoardSession);
  }
});
