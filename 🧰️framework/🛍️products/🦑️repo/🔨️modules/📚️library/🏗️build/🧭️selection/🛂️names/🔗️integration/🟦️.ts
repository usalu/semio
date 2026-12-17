/** 🔗️ The real one-owner inference agrees with the owner's own manifest: the slow load of the inference entry happens once at module load, which is setup and not the case, so the test keeps the default timeout.
 * @see ../🟦️.ts */
import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {withDeclaredTargetsV1,readBuildNameCatalogueV1} from "../🟦️.ts";
const inference=await import("../../../🕸️graph/📥️inference/🟨️.mjs");

test("the declared targets of a real owner contain every target its manifest authors",async()=>{
 const root=new URL("../".repeat(9),import.meta.url).pathname,base=readBuildNameCatalogueV1(root)!;
 const registry=JSON.parse(readFileSync(join(root,"📋️build-owners.json"),"utf8")) as {owners:{name:string;manifest:string}[]};
 const authoredOf=(manifest:string)=>Object.keys((JSON.parse(readFileSync(join(root,manifest),"utf8")) as {targets?:object}).targets??{});
 const owner=registry.owners.find(row=>row.manifest.endsWith("project.json")&&authoredOf(row.manifest).length>0)!,authored=authoredOf(owner.manifest);
 const result=await withDeclaredTargetsV1(root,["run",owner.name+":"+authored[0]],base,inference as never);
 for(const name of authored)expect(result.declared?.[owner.name]?.names).toContain(name);
});
