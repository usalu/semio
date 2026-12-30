import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import vectors from "./am-ime-vectors.json";
const ticket=import.meta.dirname, source="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx";
const sha=(x:string)=>createHash("sha256").update(x).digest("hex");
test("combined source retains exact draft overlay and suppresses number keys during composition",()=>{
 const desc=JSON.parse(readFileSync(ticket+"/🗑️generated/am/06/stage.json","utf8"));const stage=readFileSync(ticket+"/🗑️generated/am/06/objects/"+desc.objects[source],"utf8");const live=readFileSync(source,"utf8");
 expect(sha(stage)).toBe("b846fce857c149fb70838e164c19300805e075fb32ab42817f05766402025293");expect(sha(live)).toBe("2840b6c628c68613b5f2154c11c1bcf6aeada39e4f0e68290cd2010d78570586");
 const anchor="  const lawKey = (event: ReactKeyboardEvent<HTMLInputElement | HTMLTextAreaElement>): boolean => {\n",guard="    if (event.nativeEvent.isComposing) return false;\n";expect(stage.split(anchor)).toHaveLength(2);const merged=stage.replace(anchor,anchor+guard);expect(sha(merged)).toBe("feed1e0cf13703993b416971b94457291e304416dfec003610f77a52ddfe11e9");expect(merged.replace(anchor+guard,anchor)).toBe(stage);new Bun.Transpiler({loader:"tsx"}).transformSync(merged);
 const start=merged.indexOf("  const lawKey ="),end=merged.indexOf("  const pressNumber",start);expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);const code=new Bun.Transpiler({loader:"tsx"}).transformSync(merged.slice(start,end)+"\nreturn lawKey;");
 for(const row of vectors.cases){let prevented=0,commits=0;const make=new Function("component","commitOnBlur","draft","uiNumberStoredText","uiNumberFieldKey","uiNumberTypedValue","uiNumberKeyValue","factor","storedNumber","localized","shownText","setDraft","commitValue",code);const law=make({kind:"number"},false,"",(x:string)=>x,(key:string)=>key==="ArrowUp"||key==="PageDown"?{key,large:false}:null,(x:number)=>x,()=>5,1,1,(x:string)=>x,String,()=>commits++,()=>commits++);const result=law({nativeEvent:{isComposing:row.composing},target:{value:"1"},key:row.key,shiftKey:false,preventDefault:()=>prevented++});expect({result,prevented,commits}).toEqual({result:row.result,prevented:row.prevented,commits:row.commits});}
});
