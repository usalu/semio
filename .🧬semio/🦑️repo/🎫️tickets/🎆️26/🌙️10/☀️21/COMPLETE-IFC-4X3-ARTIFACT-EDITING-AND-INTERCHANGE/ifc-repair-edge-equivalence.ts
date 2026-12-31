/** 🧪 Compares pinned repair edge decisions and checkpoint traces against portable adversarial cases. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {Vector3} from "three";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const root=resolve(import.meta.dirname,"🗑️generated/r359-auth");
const pin="8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e";
const files=await readPinnedStandaloneIfcSite(root,pin),chunk=files.get("ifc-chunk-tprjqca1.js")!.toString();
const start=chunk.indexOf("kn=function*(jn,_n,Zn,ea,na,Kn){"),end=chunk.indexOf("},bn=!1,Un=!1,Mn=0",start);
assert.ok(start>0&&end>start);
const predicate=chunk.slice(start+3,end+1);
const trace=await Bun.file(resolve(import.meta.dirname,"ifc-r359-startup-phase-trace.ts")).text();
const match=/ra=\[\],__reject=([^;]+);for\(let da of Wn\.values\(\)\)/u.exec(trace);assert.ok(match);
const guard=new Function("On","Qn","Jn",`return ${match[1]}`) as (exact:boolean,a:number[],b:number[])=>boolean;
const make=new Function("gn","On","Dn",`let bn=false;return ${predicate}`) as (axis:(a:number[],b:number[])=>number|undefined,exact:boolean,proof:(ids:number[])=>Generator<void,boolean,void>)=>(a:number[],b:number[],p:number[],ai:number,bi:number,ci:number)=>Generator<void,bigint[]|undefined,void>;
const axis=(a:number[],b:number[])=>{const different=[0,1,2].filter(i=>a[i]!==b[i]);return different.length===1?different[0]:undefined};
const rows=await Bun.file(resolve(import.meta.dirname,"ifc-repair-edge-cases.json")).json();
let assertions=0;
for(const row of rows){
 const convert=(v:(number|string)[])=>v.map(x=>typeof x==="number"?x:x==="NaN"?NaN:Infinity),a=convert(row.a),b=convert(row.b),points=row.points.map(convert);
 const oracle=(p:number[])=>{if(![...a,...b,...p].every(Number.isFinite))return false;return new Vector3(...b as [number,number,number]).sub(new Vector3(...a as [number,number,number])).cross(new Vector3(...p as [number,number,number]).sub(new Vector3(...a as [number,number,number]))).lengthSq()===0};
 const execute=(optimized:boolean,stop?:number)=>{let proofs=0;const out:string[]=[];let checkpoints=0;const original=make(axis,row.exact,function*([,,i]){proofs++;yield;return oracle(points[i]!)});const skip=optimized&&guard(row.exact,a,b);function* work(){for(let i=0;i<points.length;i++){yield;if(skip){out.push("unknown");continue}const result=yield* original(a,b,points[i]!,0,1,i);out.push(result===undefined?"unknown":result.every(x=>x===0n)?"collinear":"noncollinear")}}const iterator=work();for(;;){if(stop!==undefined&&checkpoints===stop){iterator.return(undefined);break}const r=iterator.next();if(r.done)break;checkpoints++}return {out,proofs,checkpoints}};
 const baseline=execute(false),candidate=execute(true);assert.deepEqual(candidate,baseline,row.name);assertions++;
 for(let k=0;k<=baseline.checkpoints;k++){assert.deepEqual(execute(true,k),execute(false,k),`${row.name}: cancel at ${k}`);assertions++}
 for(let i=0;i<points.length;i++){if(baseline.out[i]!=="unknown"){assert.equal(baseline.out[i]==="collinear",oracle(points[i]!),`${row.name}: Three.js oracle`);assertions++}}
}
await readPinnedStandaloneIfcSite(root,pin);
console.log(JSON.stringify({cases:rows.length,assertions,oracle:"three.Vector3.cross",scope:"predicate decisions, simulated yielded checkpoints and cancellation"}));
