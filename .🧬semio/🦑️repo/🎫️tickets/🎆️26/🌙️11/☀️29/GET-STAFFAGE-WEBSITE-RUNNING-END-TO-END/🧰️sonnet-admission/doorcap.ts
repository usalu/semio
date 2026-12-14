import {captureNxAuthorizerSourcesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import {readNxAuthorizerMemoV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts";
const file=process.argv[3]!;
const r=await captureNxAuthorizerSourcesV1("/Users/ueli/Documents/semio",process.argv[2]!,new AbortController().signal,{installed:true,memo:{file}});
console.log("files",r.manifest.sources.length);
const m:any=await readNxAuthorizerMemoV1(file);
const abs=Object.entries(m.marks).filter(([k,v]:any)=>v.endsWith("@absent"));
console.log("absent",abs.length,JSON.stringify(abs.map(a=>a[0])).slice(0,1500));
console.log("null obs",JSON.stringify(m.observations.filter((o:any)=>o.kind==="package"&&o.candidate===null).map((o:any)=>[o.specifier,o.from.slice(-40)])).slice(0,2500));
