import {test,expect} from "bun:test";
import {fileURLToPath} from "node:url";
import fixture from "./retained-bindings.json" with {type:"json"};
import * as overlay from "../../../../../🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import * as custody from "../🟦️.ts";

test("the playground cut binds its actual overlay authority functions into the custody port",()=>{
 for(const name of fixture.names){expect(typeof (overlay as Record<string,unknown>)[name]).toBe("function");expect(typeof (custody as Record<string,unknown>)[name]).toBe("function");}
 const args=[] as unknown as Parameters<typeof custody.requireRetainedPlaygroundPreparationOverlayV1>;
 expect(()=>custody.bindRetainedPlaygroundPreparationOverlayPortV1({require:()=>undefined as never,recheck:async()=>undefined as never,selection:()=>{}})).toThrow("already bound");
 custody.bindRetainedPlaygroundPreparationOverlayPortV1({require:overlay.requireRetainedPlaygroundPreparationOverlayV1,recheck:overlay.recheckRetainedPlaygroundPreparationOverlayV1,selection:overlay.requireRetainedPlaygroundPreparationSelectionV1});
 expect(()=>overlay.requireRetainedPlaygroundPreparationSelectionV1(...args,[])).toThrow("actual-held-playground-source-cut-required");
 expect(()=>custody.requireRetainedPlaygroundPreparationOverlayV1(...args)).toThrow("actual-held-playground-source-cut-required");
});

test("the preparation custody statically reaches no playground source cut, so repo test never loads the dev command library",async()=>{
 const built=await Bun.build({entrypoints:["../🟦️.ts","../📸️replay/🟦️.ts"].map(path=>fileURLToPath(new URL(path,import.meta.url))),target:"bun",metafile:true,throw:false});
 expect(built.success).toBe(true);
 const reached=Object.entries(built.metafile!.inputs).filter(([,row])=>row.imports.some(edge=>edge.kind==="import-statement"&&edge.path.includes("🛠️dev/📸️cut/🟦️.ts"))).map(([path])=>path);
 expect(reached).toEqual([]);
},120_000);
