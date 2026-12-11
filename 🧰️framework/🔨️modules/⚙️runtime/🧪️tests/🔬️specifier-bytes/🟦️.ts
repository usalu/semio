/** 🔬️ Contract: the source scanner of the runtime answers every import specifier as the characters the source wrote, never as the UTF-8 bytes of them read as Latin-1 (Bun 1.3.14's `Transpiler.scan` and `scanImports` did that; the pinned runtime must not, so this runs as a regression test against it), for ASCII, accented, emoji with variation selector and decomposed (NFD) names alike; the expected specifiers are built by the test, and an independent regular expression over the same source is the oracle.
 * @see ../../🍞️bun/🧩️tooling/🟦️.ts */
import {expect,test} from "bun:test";
import {TranspilerV1} from "../../🔬️source/🟦️.ts";

const names=["./plain.ts","./café.ts","./café.ts","../\u{1F7E6}️.ts","../\u{1F9EC}️\u{1F523}️/\u{1F7E6}️.json","./é\u{1F7E6}️.ts","./日本.ts"];

for(const name of names)test("a static import of "+JSON.stringify(name)+" keeps its characters",()=>{
 const source="import a from "+JSON.stringify(name)+";\nexport {a};\n",scanner=new TranspilerV1({loader:"ts"});
 const oracle=[...source.matchAll(/from "([^"]+)"/gu)].map(row=>row[1]);
 expect(scanner.scan(source).imports.map(row=>row.path)).toEqual(oracle);
 expect(scanner.scanImports(source).map(row=>row.path)).toEqual(oracle);
 expect(oracle).toEqual([name]);
});

test("a dynamic import and a require keep their characters, a normalization form is not changed",()=>{
 const scanner=new TranspilerV1({loader:"ts"}),nfd="./café.ts";
 expect(scanner.scan('import("./\u{1F7E6}️.ts");').imports.map(row=>row.path)).toEqual(["./\u{1F7E6}️.ts"]);
 expect(scanner.scanImports('require("'+nfd+'");').map(row=>row.path)).toEqual([nfd]);
 expect(scanner.scanImports('require("./café.ts");').map(row=>row.path)[0]).not.toBe(nfd);
});
