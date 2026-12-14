import {nxAuthorizerMemoBaseV1,nxAuthorizerMemoFileV1,readNxAuthorizerMemoV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts";
import {statSync} from "node:fs";
const W="/Users/ueli/Documents/semio",e=process.argv[2]!;const f=nxAuthorizerMemoFileV1(nxAuthorizerMemoBaseV1(process.env),W,e,true);const m:any=await readNxAuthorizerMemoV1(f);
console.log(f,statSync(f).mtime.toISOString(),m.implementation);
console.log("marks",Object.keys(m.marks).length,"absent",Object.values(m.marks).filter((v:any)=>v.endsWith("@absent")).length);
console.log("proc mark",JSON.stringify(Object.entries(m.marks).filter(([k])=>k.includes("process/artifacts/publication"))));
console.log("obs pkg",m.observations.filter((o:any)=>o.kind==="package").length,JSON.stringify(m.observations.filter((o:any)=>o.kind==="package"&&String(o.specifier).includes("process/artifacts/publication"))).slice(0,800));
console.log("obs null",JSON.stringify(m.observations.filter((o:any)=>o.kind==="package"&&o.candidate===null).map((o:any)=>o.specifier)).slice(0,1500));
