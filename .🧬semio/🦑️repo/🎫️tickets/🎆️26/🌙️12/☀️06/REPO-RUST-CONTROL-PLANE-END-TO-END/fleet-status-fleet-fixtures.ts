import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {readRemoteExecutionFleetFactsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";

const root=process.cwd(),environment={...process.env};
const recorded=new Map<string,string>();
const recorder=(async(input:RequestInfo|URL,init?:RequestInit)=>{const response=await fetch(input,init),url=String(input);recorded.set(new URL(url).pathname,await response.clone().text());return response;}) as typeof fetch;
const faults:unknown[]=[];
await readRemoteExecutionFleetFactsV1({root,environment,cacheFault:fault=>{faults.push(fault);}},recorder);
const table=JSON.parse(recorded.get("/v1/fleet/load")!),status=JSON.parse(recorded.get("/status")!);

const sample=(crate:string,slot:string,components:Record<string,string>,values?:Record<string,string>)=>({crate,slot,atMs:5,components,...values===undefined?{}:{values}});
const slot=(text:string)=>createHash("sha256").update(text).digest("hex");
const digest=(text:string)=>createHash("sha256").update(text).digest("hex").slice(0,16);
const documents=[
 {version:1,atMs:9,samples:[sample("alpha",slot("a"),{source:digest("1"),toolchain:digest("t"),"extern:serde":digest("x")},{"args.cfg":"--cfg a"}),sample("beta",slot("b"),{source:digest("2"),platform:digest("p")})]},
 {version:1,atMs:9,samples:[sample("alpha",slot("a"),{source:digest("1"),toolchain:digest("u"),"extern:serde":digest("y")},{"args.cfg":"--cfg b"}),sample("beta",slot("b"),{source:digest("3"),platform:digest("p")}),sample("gamma",slot("c"),{source:digest("4")})]},
];
const blobs=new Map(documents.map(document=>{const text=JSON.stringify(document);return [createHash("sha256").update(text).digest("hex"),text] as const;}));
const withKeys=structuredClone(table);
withKeys.machines.forEach((row:any,index:number)=>{if(index<2){const [blob]=[...blobs.keys()].slice(index,index+1);row.counters.keySamples={blob,count:documents[index]!.samples.length,atMs:9};}});
const retention={version:1,mode:"dry-run",sweptAt:7,entries:10,declared:9,live:8,grace:1,stale:{a:2},unreached:0,retired:1,refused:{},examples:["x"]};
const withExtras={...status,retention,claims:{active:2.9,waiting:-1,oldestSeconds:"x"}};

const cases=[] as unknown[];
for(const [name,tableBody,statusBody,statusCode] of [["live",table,status,200],["keys-and-retention",withKeys,withExtras,200],["cache-http-fault",table,{},503],["cache-malformed",table,{counters:[]},200]] as const){
 const found:unknown[]=[];
 const fetcher=(async(input:RequestInfo|URL)=>{
  const url=new URL(String(input));
  if(url.pathname==="/v1/fleet/load")return new Response(JSON.stringify(tableBody));
  if(url.pathname==="/status")return new Response(JSON.stringify(statusBody),{status:statusCode});
  const blob=url.pathname.split("/").pop()!;
  return blobs.has(blob)?new Response(blobs.get(blob)):new Response("",{status:404});
 }) as typeof fetch;
 const fact=await readRemoteExecutionFleetFactsV1({root,environment,cacheFault:fault=>{found.push(fault);}},fetcher);
 cases.push({name,table:tableBody,status:statusBody,statusCode,blobs:Object.fromEntries(blobs),fact,fault:found[0]??null});
}
writeFileSync(process.argv[2]!,JSON.stringify({version:1,cases},null,1)+"\n");
console.log("cases",cases.length,JSON.stringify(faults));
