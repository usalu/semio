import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import cases from "./maintenance-image-selection.json";

test("maintenance keeps actual authenticated placement through the callback",async()=>{
 const {loadProductFunctionsV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts"));
 const source=pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧹️pruning/🏪️budget/📍️compiler.ts")),db=new Database(":memory:");
 try{for(const row of cases){const events:string[]=[],invocation={capabilities:{}},control={},adoptedControl={},image={root:row.platform==="darwin"&&row.registered?"/adopted":"/rust",close:async()=>events.push("close")},placement={root:"/adopted"},failure=Error("adoption refused");
  const ports={resolve,repositoryCompilerHostV1:(root:string,workspace:string)=>{expect([root,workspace]).toEqual(["/repo","/repo"]);return root;},callerMachineRootV1:()=>"/repo",callerMachineWorkspaceV1:()=>"/repo",process:{platform:row.platform},repositoryRegisteredDarwinCompilerPlacementV1:async(root:string,actual:unknown)=>{expect(root).toBe("/repo");expect(actual).toBe(control);events.push("registered");return row.registered?placement:undefined;},withAdoptedDarwinCompilerChildV1:async(p:unknown,i:unknown,c:unknown,body:Function)=>{events.push("adopt");expect([p,i,c]).toEqual([placement,invocation,control]);if(row.refused)throw failure;return body(image,adoptedControl);},openRepositoryCachePartitionV1:async(root:string,partition:string,c:unknown)=>{events.push("open");expect([root,partition,c]).toEqual(["/repo","rust",control]);return image;}};
  const fn=(await loadProductFunctionsV1(source,["withExistingMaintenanceCompilerImageV1"],ports)).withExistingMaintenanceCompilerImageV1;let observed:unknown;
  try{observed=await fn("/repo",invocation,control,async(actual:unknown,phase:unknown)=>{events.push("body");expect(actual).toBe(image);expect(phase).toBe(row.registered&&row.platform==="darwin"?adoptedControl:control);return image.root;});}catch(error){expect(error).toBe(failure);}
  expect(events).toEqual(row.events);expect(observed??null).toBe(row.result);
  const oracle=db.query("select case when ?1='darwin' and ?2 then '/adopted' else '/rust' end root").get(row.platform,Number(row.registered)) as {root:string};if(!row.refused)expect(observed).toBe(oracle.root);
 }}finally{db.close();}
});
