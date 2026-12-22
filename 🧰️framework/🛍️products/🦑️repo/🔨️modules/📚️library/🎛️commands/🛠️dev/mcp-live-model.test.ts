import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {stageLiveMcpModelV1} from "./mcp-live-model.ts";
import fixture from "./mcp-live-model.json" with {type:"json"};
import {readFileSync} from "node:fs";

test("the developer gateway connects the issued live model stages",()=>{
 const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain("stageLiveMcpModelV1");
 expect(source).toContain('runPlaygroundStageV1(this.root,"generated"');
 expect(source).toContain('runPlaygroundStageV1(this.root,"model-passes"');
 expect(source).toContain('scan:"all"');
 expect(source).toContain("withContainedScriptInvocationV1(invocation");
 expect(source).toContain("withScriptInvocationSignalV1(inner,signal");
});

test("the selected live publisher receives the actual generated inputs and model facet",async()=>{
 const calls:unknown[]=[],signal=new AbortController().signal;
 await stageLiveMcpModelV1({workspace:fixture.workspace,catalogRoot:fixture.catalogRoot,selection:{root:fixture.workspace,catalogRoot:fixture.catalogRoot,pluginId:fixture.pluginId},mode:"prototype",signal},{generated:async variant=>{calls.push(["generated",variant]);return fixture.generated;},model:async request=>{calls.push(["model",request]);}});
 using db=new Database(":memory:");const oracle=db.query("SELECT json_object('profile',?1,'facet','model','generated',json(?2),'passes',json_array(json_object('selected',json_array(?3),'freshLane',json('false')))) AS value").get(fixture.mode,JSON.stringify(fixture.generated),fixture.pluginId) as {value:string};expect(calls).toEqual([["generated",fixture.pluginId],["model",JSON.parse(oracle.value)]]);
});

test("refuses another checkout or catalog and stops before model after cancellation",async()=>{
 const stop=new AbortController(),base={workspace:fixture.workspace,catalogRoot:fixture.catalogRoot,selection:{root:fixture.workspace,catalogRoot:fixture.catalogRoot,pluginId:fixture.pluginId},mode:"prototype" as const,signal:stop.signal};let models=0;const ports={generated:async()=>fixture.generated,model:async()=>{models++;}};
 await expect(stageLiveMcpModelV1({...base,selection:{...base.selection,root:"/other"}},ports)).rejects.toThrow();await expect(stageLiveMcpModelV1({...base,selection:{...base.selection,catalogRoot:"/other"}},ports)).rejects.toThrow();await expect(stageLiveMcpModelV1(base,{...ports,generated:async()=>{stop.abort(Error("cancelled"));return fixture.generated;}})).rejects.toThrow("cancelled");expect(models).toBe(0);
});
