import { expect, mock, test } from "bun:test";
import { fileURLToPath } from "node:url";
const calls: unknown[][] = [];
mock.module(fileURLToPath(new URL("../../../🟦️.ts", import.meta.url)), () => ({ensureRendererEngine: async (...args: unknown[]) => {calls.push(args);}}));
test("the renderer child forwards the issued launch and exact selected identity", async () => {
  const {runPlaygroundStageV1}=await import("../🟦️.ts");
  const launch = {control:{signal:new AbortController().signal}} as any;
  const request = {version:1 as const,stage:"renderer-engine" as const,workspace:"/fixture",variant:"remodel",profile:"prototype",deferPuzzle:true,engine:"surface"};
  expect(await runPlaygroundStageV1(request,launch)).toEqual({});
  expect(calls).toEqual([["/fixture",launch,"remodel","prototype",true,"surface"]]);
  await expect(runPlaygroundStageV1(request)).rejects.toThrow();
});
