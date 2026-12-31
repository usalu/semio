/** 📐 Constructs a controlled native-inch private IFC4 wall from the pinned rail graph. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import spec from "./IFC4-INCH-WALL-CASE.json";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";
type Change={id:number;before:string;after:string};
/** 🧱 Returns authored source and the expected six-token wall edit. */
export async function buildRailInchFixture(){
 const {before:baseline}=await buildRailMmFixture();assert.equal(createHash("sha256").update(baseline).digest("hex"),spec.baselineSha256);
 const match=/^([\s\S]*?\nDATA;\r?\n)([\s\S]*?)(\r?\nENDSEC;[\s\S]*)$/u.exec(baseline);assert.ok(match);const rows=new Map<number,string>();
 for(const line of match[2].split(/\r?\n/u)){const id=/^#(\d+)=/u.exec(line)?.[1];assert.ok(id);assert.ok(!rows.has(Number(id)));rows.set(Number(id),line)}
 const apply=(changes:readonly Change[])=>{for(const {id,before,after} of changes){const line=rows.get(id);assert.ok(line,"Missing #"+id);assert.equal(line.split(before).length,2,"Unexpected field #"+id);rows.set(id,line.replace(before,()=>after))}};
 apply(spec.changes);for(const line of spec.unitRecords){const id=Number(/^#(\d+)=/u.exec(line)?.[1]);assert.ok(id&&!rows.has(id));rows.set(id,line)}
 const serialize=()=>match[1]+[...rows].sort(([a],[b])=>a-b).map(([,line])=>line).join("\n")+match[3];const before=serialize();apply(spec.edit);const after=serialize();return {before,after};
}
