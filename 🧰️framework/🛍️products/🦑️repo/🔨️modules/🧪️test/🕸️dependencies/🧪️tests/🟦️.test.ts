import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {build} from "esbuild";

test("Cargo metadata parser is a required captured package edge",async()=>{
 const root=process.cwd(),owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🕸️dependencies/🟨️.mjs",source=readFileSync(resolve(root,owner),"utf8");
 const sites=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts"));
 expect(sites.closureLiteralSitesV1(owner,source).find((row:any)=>row.specifier==="@iarna/toml")).toMatchObject({kind:"static",lenient:false,scanned:true});
 const oracle=await build({stdin:{contents:source,sourcefile:owner,resolveDir:dirname(resolve(root,owner)),loader:"js"},bundle:true,packages:"external",write:false,metafile:true,platform:"node",format:"esm",logLevel:"silent"});
 expect(Object.values(oracle.metafile!.outputs).flatMap((row:any)=>row.imports).some((row:any)=>row.path==="@iarna/toml"&&row.external)).toBe(true);
});
