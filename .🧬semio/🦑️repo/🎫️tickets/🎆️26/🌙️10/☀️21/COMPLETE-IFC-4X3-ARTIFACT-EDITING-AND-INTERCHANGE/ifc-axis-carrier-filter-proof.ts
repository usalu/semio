import assert from "node:assert/strict";
import {resolve,dirname} from "node:path";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {filterAxisCarriers} from "./ifc-axis-carrier-filter-overlay.ts";
import cases from "./ifc-grid-axes-cases.json";
import tags from "./ifc-grid-labels-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const path=resolve(root,"🧪️prototype/axis-preview.ts");
const before=readFileSync(path,"utf8"),mode=process.argv.at(-1);
assert.ok(mode==="original"||mode==="filtered");
const tested=mode==="original"?before:filterAxisCarriers(before);
assert.equal(tested.split('ifcIsSubtype(p.name,"IFCPRODUCT")').length,2);
const source=tested.replace('ifcIsSubtype(p.name,"IFCPRODUCT")','countAxisSubtype(p.name)')+
 `\nfunction countAxisSubtype(name:string){globalThis.axisSubtypeCalls=(globalThis.axisSubtypeCalls??0)+1;return ifcIsSubtype(name,"IFCPRODUCT");}\n`;
Bun.plugin({name:"axis-carrier-analysis",setup(builder){
 builder.onLoad({filter:/axis-preview[.]ts$/u},args=>args.path===path?{contents:source,loader:"ts",resolveDir:dirname(path)}:undefined);
}});
const {inspectAxisLines}=await import(path),{parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));
const input=await Bun.file(resolve(root,"🧪️fixtures/official/grid-placement.ifc")).text();
const extra=Array.from({length:10000},(_,i)=>"#"+(900000+i)+"=IFCCARTESIANPOINT((0.,0.));\r\n").join("");
const neutral=cases.segments.map(({item,points})=>({kind:"grid",axisTag:tags.find(x=>x.curve===item)?.tag,productId:BigInt(cases.product),representationId:BigInt(cases.representation),itemId:BigInt(item),points}));
for(const [name,bytes] of [["official",input],["extended",input.replace(/ENDSEC;\s*END-ISO-10303-21;/u,match=>extra+match)]]){
 const snapshot=await parseIfc4x3Step(bytes!);
 const state=globalThis as typeof globalThis&{axisSubtypeCalls:number};
 state.axisSubtypeCalls=0;
 const t=performance.now(),out=await inspectAxisLines(snapshot),elapsed=performance.now()-t;
 assert.deepEqual(out,{lines:neutral,unsupported:[]});
 const output=JSON.stringify(out,(_,x)=>typeof x==="bigint"?String(x):x);
 console.log(JSON.stringify({name,mode,entities:snapshot.entities.length,subtypeCalls:state.axisSubtypeCalls,elapsedMs:elapsed,sha256:createHash("sha256").update(output).digest("hex")}));
}
