/** 📐 Constructs a controlled, isolated native-inch column from the pinned Psets model. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {original} from "./ifc4-depth-proof.ts";
import spec from "./IFC4-INCH-COLUMN-CASE.json";

/** 🧱 Returns the authored fixture and the single-token expected depth edit. */
export function inchColumnFixture(){
 const source=original();assert.equal(createHash("sha256").update(source).digest("hex"),spec.sourceSha256);
 const match=/^([\s\S]*?\nDATA;\n)([\s\S]*?)(ENDSEC;\nEND-ISO-10303-21;\n)$/u.exec(source);assert.ok(match);
 const rows=new Map<number,string>();for(const line of match[2].trimEnd().split("\n")){const id=/^#(\d+)=/u.exec(line)?.[1];assert.ok(id);assert.ok(!rows.has(Number(id)));rows.set(Number(id),line)}
 for(const {id,before,after} of spec.changes){const line=rows.get(id);assert.ok(line);assert.equal(line.split(before).length,2,"controlled field #"+id);rows.set(id,line.replace(before,()=>after))}
 for(const line of spec.unitRecords){const id=Number(/^#(\d+)=/u.exec(line)?.[1]);assert.ok(id&&!rows.has(id));rows.set(id,line)}
 const needed=new Map<number,string>(),pending=[...spec.roots];for(let i=0;i<pending.length;i++){const id=pending[i];if(needed.has(id))continue;const line=rows.get(id);assert.ok(line,"missing dependency #"+id);needed.set(id,line);const args=line.slice(line.indexOf("=")+1).replace(/'(?:''|[^'])*'/gu,"''");for(const ref of args.matchAll(/#(\d+)/gu))pending.push(Number(ref[1]))}
 const serialize=()=>match[1]+[...needed].sort(([a],[b])=>a-b).map(([,line])=>line).join("\n")+"\n"+match[3];
 const before=serialize(),line=needed.get(spec.solid)!;assert.equal(line,"#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,120.);");needed.set(spec.solid,line.replace(",120.);",",144.);"));const after=serialize();assert.equal(after,before.replace(line,needed.get(spec.solid)!));return {before,after};
}
