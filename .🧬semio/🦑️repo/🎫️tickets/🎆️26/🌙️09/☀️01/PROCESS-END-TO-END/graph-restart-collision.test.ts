import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const stamps=await import(pathToFileURL(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🟨️.mjs")).href);
const {OwnedCommandFailure}=await import(pathToFileURL(resolve(root,"🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📪️outcome/🟦️.ts")).href);
const cases=await Bun.file(new URL("./graph-restart-collision.json",import.meta.url)).json();
test("the managed outcome loses the two restart causes",()=>{
 const rows=cases.map(row=>stamps.staleImplementationOfV1(new OwnedCommandFailure("repository:command",{version:1,status:row.status,signal:row.signal}),{SEMIO_LANGUAGE:"en"}));
 expect(rows.map(row=>row.origin)).toEqual(cases.map(row=>row.observedOrigin));
 expect(rows[0]).toEqual(rows[1]);
});
