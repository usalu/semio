import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
const t=import.meta.dirname,g=join(t,"🗑️generated"),sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
test("selected importer uses zero for omitted IFC storey elevations",async()=>{
 const review=await readFile(join(g,"bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json"));expect(sha(review)).toBe("9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69");
 const row=JSON.parse(review.toString()).changes.find((r:any)=>r.path.endsWith("🏗️ifc/🏛️spatial/🦀️.rs"));expect(row.after).toBe("d353ebc394086add7678e9c52ad051cd673a7bb3ca7b0163eacc9a32055b81cd");
 const source=await readFile(join(g,"sheet-objects",row.after));expect(sha(source)).toBe(row.after);expect(source.toString()).toContain("let elevation = real(args, 9).unwrap_or(0.0);");expect(source.toString()).toContain("next - row.elevation");
 const fixture=await readFile(join(t,"ifc-storey-placement-no-elevation.ifc"));expect(sha(fixture)).toBe("5f876d53705c4abb710612867a59e321c02a4b49c115b6a4287097599d25be6b");
 const input=[{name:"Ground",declared:null},{name:"Upper",declared:null}].map(x=>({...x,elevation:x.declared??0})).sort((a,b)=>a.elevation-b.elevation);
 const firstHeight=input[1].elevation-input[0].elevation,secondBase=firstHeight;
 expect(firstHeight).toBe(0);expect(secondBase).toBe(0);
 expect(firstHeight).not.toBe(3.2);
});
