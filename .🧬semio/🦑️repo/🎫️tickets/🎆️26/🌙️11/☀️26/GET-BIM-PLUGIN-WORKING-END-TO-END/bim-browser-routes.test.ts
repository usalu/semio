import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./bim-browser-routes.vectors.json";
import { browserCoreNamesV1, browserResourcePathsV1, requireBrowserResourcesV1 } from "./bim-browser-routes.mjs";

test("checks exact verified hashed tree for BIM and shard",()=>{
 const paths=browserResourcePathsV1("/🔌️plugin-modules.1234567890abcdef/🏬️bim/");
 expect(paths.manifest).toBe("/🔌️plugin-modules.1234567890abcdef/🏬️bim/🔣️.json");
 expect(paths.shard).toBe("/🔌️plugin-modules.1234567890abcdef/🧵️shard/🟨️shard-worker.js");
 const core=paths.module+"example.core.wasm.gz.bin",responses=new Map([[paths.manifest,200],[paths.bridge,200],[paths.shard,200],[core,200]]);
 expect(()=>requireBrowserResourcesV1(responses,paths,[core])).not.toThrow();
 responses.delete(paths.shard);responses.set("/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js",200);
 expect(()=>requireBrowserResourcesV1(responses,paths,[core])).toThrow();
 responses.set(paths.shard,500);expect(()=>requireBrowserResourcesV1(responses,paths,[core])).toThrow();
});

test("legacy path is supported and foreign or malformed trees are refused",()=>{
 expect(browserResourcePathsV1().shard).toBe("/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js");
 for(const value of ["//evil/🏬️bim/","/🔌️plugin-modules.1234567890ABCDEF/🏬️bim/","/🔌️plugin-modules.1234567890abcdef/🏬️bim/../"])expect(()=>browserResourcePathsV1(value)).toThrow();
});


test("uses exact declared transpile core names and refuses unsafe or ambiguous paths",()=>{
 const receipt={rawComponentSha256:"a".repeat(64),transpile:{files:[{path:"x.core.wasm"},{path:"x.core2.wasm"},{path:"bridge.js"}]}};
 expect(browserCoreNamesV1(receipt,"a".repeat(64))).toEqual(["x.core.wasm","x.core2.wasm"]);
 expect(()=>browserCoreNamesV1(receipt,"b".repeat(64))).toThrow();
 expect(()=>browserCoreNamesV1({...receipt,transpile:{files:[{path:"../x.core.wasm"}]}},"a".repeat(64))).toThrow();
 expect(()=>browserCoreNamesV1({...receipt,transpile:{files:[{path:"x.core.wasm"},{path:"x.core.wasm"}]}},"a".repeat(64))).toThrow();
});


test("route mapping agrees with SQLite neutral vectors",()=>{
 using db=new Database(":memory:");const q=db.query("select substr(?1,1,length(?1)-length('🏬️bim/')) || '🧵️shard/🟨️shard-worker.js' as shard");
 for(const row of vectors.cases){expect((q.get(row.route) as {shard:string}).shard).toBe(row.shard);expect(browserResourcePathsV1(row.route.includes(".")?row.route:undefined).shard).toBe(row.shard);}
});
