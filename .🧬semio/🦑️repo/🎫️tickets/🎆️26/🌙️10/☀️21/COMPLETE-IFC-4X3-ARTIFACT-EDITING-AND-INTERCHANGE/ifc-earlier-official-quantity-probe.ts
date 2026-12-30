import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
const standards=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards"),dir=resolve(standards,"🔖️2x3/🪆️subsets/🧱️base");
const fixture=resolve(dir,"🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),bytes=new Uint8Array(await Bun.file(fixture).arrayBuffer()),source=new TextDecoder().decode(bytes);
const io=await import(dir+"/🚪️io/🟦️.ts"),reader=await import(dir+"/🧬️schema/📐️geometry/📖️reader/🟦️.ts"),cat=await import(dir+"/🧬️schema/📚️catalog/🟦️.ts"),{queryEarlierProperties}=await import(resolve(standards,"../🔎️details/✏️edit/earlier_property_query.ts"));
const snapshot=io.decodeIfc2x3(source),graph=Object.assign(new reader.Ifc2x3GeometryGraph(snapshot.document),{header:()=>snapshot.document.header}),catalog={attributes:cat.ifc2x3AttributeDeclarations,subtype:cat.ifc2x3IsSubtype};
const result=await queryEarlierProperties(graph,catalog,{product:44n,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{});console.log("QUERY",JSON.stringify(result,(k,v)=>typeof v==="bigint"?v.toString():v));
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const model=api.OpenModel(bytes);try{console.log("SHA",createHash("sha256").update(bytes).digest("hex"));for(const id of [44,53,54,55,56,57])console.log("WEBIFC",id,JSON.stringify(api.GetLine(model,id)))}finally{api.CloseModel(model);api.Dispose()}
