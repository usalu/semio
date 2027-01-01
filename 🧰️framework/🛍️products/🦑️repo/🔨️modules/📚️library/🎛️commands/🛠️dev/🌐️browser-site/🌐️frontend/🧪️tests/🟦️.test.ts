import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import fixture from "./🔣️.json" with { type: "json" };

test("the compiler borrows the frozen source, with the original checkout holding the artifacts", async () => {
  const oracle = new Database(":memory:");
  try {
    for (const example of fixture) {
      const expected = oracle.query("select length($configured) + $pathUnits + 1 > 256 and length($default) < length($configured) and $device = $sourceDevice as result")
        .get({$default:example.default,$configured:example.configured,$device:example.device,$sourceDevice:example.sourceDevice,$pathUnits:example.pathUnits}) as {result:number};
      expect(Boolean(expected.result)).toBe(example.useDefault);
      const events: string[] = [];
      const root = "/source", digest = "f".repeat(64), overlay = "/overlay";
      const ports = {
        requireFrozenReleaseSourceLaneV1: () => { events.push("source"); return {sourceRoot:root,sourceDigest:digest}; },
        requireCheckoutSnapshotRootV1: async () => ({digest,files:1,bytes:2}),
        checkoutSnapshotProtocolV1: () => ({rowsName:".rows",shortBase:{variable:"SEMIO_TEST_FRONTEND_LAYOUT"}}),
        shortLandOverlayProjectedRootV1: () => example.configured,
        overlaySchema: {definitions:{Policy:{const:{maximumPathCharacters:256}}}},
        join: (...parts:string[]) => parts.join("/"),
        stat: async () => ({size:1}),
        visitCheckoutSnapshotRowLinesV1: async (_root: string,_size: number,_signal: AbortSignal, read: (line:string)=>void) => {
          read("f\t" + "a".repeat(example.pathUnits));
          return {digest};
        },
        landOverlayBaseV1: (_workspace: string, environment = process.env) => "SEMIO_TEST_FRONTEND_LAYOUT" in environment ? example.configured : example.default,
        checkoutDeviceOfV1: (path: string) => {
          expect([root, example.default]).toContain(path);
          return path === root ? example.sourceDevice : example.device;
        },
        materializePlaygroundSourceOverlayV1: async (_workspace: string, source: string, actual: string, destination: string) => {
          expect([source,actual,destination]).toEqual([root,digest,overlay]);
          events.push("copy");
        },
        withShortLandSourceOverlayV1: async (_workspace: string, source: string, _extent: unknown, _control: unknown, compile: (root:string)=>Promise<string>, environment: NodeJS.ProcessEnv) => {
          expect(source).toBe(root);
          expect(!("SEMIO_TEST_FRONTEND_LAYOUT" in environment)).toBe(example.useDefault);
          events.push("hold");
          const result = await compile(overlay);
          events.push("retire");
          return result;
        },
      };
      const { withFrozenBrowserFrontendV1 } = await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url), ["withFrozenBrowserFrontendV1"], ports);
      const previous = process.env.SEMIO_TEST_FRONTEND_LAYOUT;
      process.env.SEMIO_TEST_FRONTEND_LAYOUT = "configured";
      try {
        expect(await withFrozenBrowserFrontendV1("/workspace", {}, {}, {}, async (root: string, environment: Record<string,string>) => {
          expect(root).toBe(overlay);
          expect(environment).toEqual({SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:"/workspace",SEMIO_WORKSPACE_ROOT:overlay,REPO_ROOT:"/workspace"});
          events.push("compile");
          return "verified";
        })).toBe("verified");
        expect(events).toEqual(["source","hold","copy","source","compile","source","retire"]);
      } finally {
        if(previous===undefined)delete process.env.SEMIO_TEST_FRONTEND_LAYOUT;
        else process.env.SEMIO_TEST_FRONTEND_LAYOUT=previous;
      }
    }
  } finally { oracle.close(); }
});
