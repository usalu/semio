import {createRequire} from "node:module";
import {resolve} from "node:path";
const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js")),api=new web.IfcAPI();
await api.Init();
const file=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc"),bytes=new Uint8Array(await Bun.file(file).arrayBuffer()),m=api.OpenModel(bytes);
try{
 const all=api.GetAllLines(m),incoming=new Map<number,number[]>();
 for(let i=0;i<all.size();i++){const id=all.get(i),r=api.GetRawLineData(m,id);const scan=(x:any)=>{if(!x||typeof x!=="object")return;if(Array.isArray(x)){x.forEach(scan);return}if(x.type===5){incoming.set(x.value,[...(incoming.get(x.value)??[]),id]);return}Object.values(x).forEach(scan)};scan(r.arguments)}
 const solids=api.GetLineIDsWithType(m,web.IFCEXTRUDEDAREASOLID);console.log("solids",solids.size());
 for(let i=0;i<Math.min(solids.size(),25);i++){const id=solids.get(i),line=api.GetLine(m,id);let frontier=[id],levels:any[]=[];for(let j=0;j<4;j++){frontier=[...new Set(frontier.flatMap(x=>incoming.get(x)??[]))];levels.push(frontier.map(x=>({id:x,type:api.GetLine(m,x)?.constructor.name})));}console.log(JSON.stringify({line,levels}));}
}finally{api.CloseModel(m);api.Dispose()}
