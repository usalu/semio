import {expect,test} from "bun:test";
import {javascriptDependencyProviderMissingV1} from "../../🟦️.ts";

/** 📛️ A declared edge whose package is missing from the store is refused with the package, its range, the place the walk started from and the manifest that declares the edge, each bounded, so a worker that cannot ready names what its store lacks and who asked for it (g1-m12 said only "Required declared runtime provider missing" for 18 runs). */
test("the missing-provider fault names the package, its range, the starting place and the declaring manifest",()=>{
 const text=javascriptDependencyProviderMissingV1("@scope/dep","^1.0.0","j/aaaaaaaaaaaaaaaaaaaa/w/0","pkg/a/package.json");
 expect(text).toBe('Required declared runtime provider missing {"package":"@scope/dep","range":"^1.0.0","from":"j/aaaaaaaaaaaaaaaaaaaa/w/0","manifest":"pkg/a/package.json"}');
 expect(JSON.parse(text.slice(text.indexOf("{")))).toEqual({package:"@scope/dep",range:"^1.0.0",from:"j/aaaaaaaaaaaaaaaaaaaa/w/0",manifest:"pkg/a/package.json"});
});

test("every named part is bounded",()=>{
 const long="x".repeat(500),row=JSON.parse(javascriptDependencyProviderMissingV1(long,long,long,long).replace(/^[^{]*/u,""));
 expect([row.package.length,row.range.length,row.from.length,row.manifest.length]).toEqual([128,128,128,200]);
});
