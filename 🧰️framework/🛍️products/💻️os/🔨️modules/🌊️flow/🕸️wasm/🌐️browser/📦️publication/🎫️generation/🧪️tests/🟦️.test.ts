import observerSchema from "../🧬️schema/📋️observer.json";
import observerVectors from "./📋️observer.json";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {join,resolve} from "node:path";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import project from "../../../../../🎁️browser-package/📦️packages/🦀️rust/📋️project.json";
import flow from "../../🧬️schema/🔣️.json";
import {flowBrowserGenerationBindingV1} from "../🟦️.ts";
test("authored Flow wasm task projects its exact managed browser output",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const mode="release",task={id:project.name+":wasm:"+mode,project:project.name,target:"wasm",configuration:mode,root:project.root,definition:{outputs:project.targets.wasm.outputs,metadata:project.targets.wasm.metadata}};
 const root=resolve("fixture-products"),binding=flowBrowserGenerationBindingV1(task,root,fixture);
 expect(binding).toEqual({producer:task.id,graph:fixture.graph,outputs:[{path:join(root,"browser","release",flow.definitions.Protocol.const.namespace),owner:flow.definitions.Protocol.const.sourceOwner+"/Cargo.toml:flow-browser"}]});
 for(const change of [(x:any)=>x.id="other:wasm:release",(x:any)=>x.root="other",(x:any)=>x.configuration="prototype",(x:any)=>x.definition.outputs=[],(x:any)=>x.definition.metadata.semio.wasmPackageSourceV1.sourceOwner="foreign"]){const copy=structuredClone(task);change(copy);expect(()=>flowBrowserGenerationBindingV1(copy,root,fixture)).toThrow();}
});

test("keeps native observers outside the graph and prepared producer scopes",async()=>{
 const validate=new Ajv({strict:false}).compile(observerSchema);
 const {publishFlowBrowserPackage}=await import("../../🟦️.ts");
 for(const row of observerVectors){
  const capabilities=row.graph?{flowTask:{}}:{};
  const options={...(row.graph?{taskSource:{}}:{}),...(row.prepared?{cut:{}}:{}),...(row.native?{onPublished:async()=>{throw Error("Detached observer ran");}}:{})};
  const allowed=validate(row);
  expect(()=>publishFlowBrowserPackage({} as never,{capabilities} as never,options as never)).toThrow(allowed?/package/i:/native Flow publication observer/i);
 }
});
