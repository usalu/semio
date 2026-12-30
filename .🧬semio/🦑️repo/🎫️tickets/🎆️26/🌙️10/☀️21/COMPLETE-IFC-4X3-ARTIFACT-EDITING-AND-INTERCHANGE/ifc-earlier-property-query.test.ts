import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import {resolve} from "node:path";
import vectors from "./ifc-earlier-property-query-cases.json";
import budgets from "./ifc-earlier-property-budget-cases.json";
import budgetSchema from "./ifc-earlier-property-budget.schema.json";
import schema from "./ifc-earlier-property-query.schema.json";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
import {provePrivateLabel} from "./ifc-earlier-private-label-core.ts";
const standards=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
const specs={IFC4:{dir:"4️⃣4/🪆️subsets/✳️any",prefix:"ifc4",reader:"Ifc4GeometryGraph",product:30n},IFC2X3:{dir:"🔖️2x3/🪆️subsets/🧱️base",prefix:"ifc2x3",reader:"Ifc2x3GeometryGraph",product:17n}} as const;
async function inputs(edition:keyof typeof specs,variant="private",transform:(source:string)=>string=source=>source){
 const spec=specs[edition],io=await import(resolve(standards,spec.dir,"🚪️io/🟦️.ts")),reader=await import(resolve(standards,spec.dir,"🧬️schema/📐️geometry/📖️reader/🟦️.ts")),cat=await import(resolve(standards,spec.dir,"🧬️schema/📚️catalog/🟦️.ts"));
 const source=transform(await makeFixture(edition,variant)),snapshot=edition==="IFC4"?io.decodeIfc4(source):io.decodeIfc2x3(source),graph=Object.assign(new reader[spec.reader](edition==="IFC4"?snapshot:snapshot.document),{header:()=>edition==="IFC4"?snapshot.header:snapshot.document.header}),catalog={attributes:cat[spec.prefix+"AttributeDeclarations"],subtype:cat[spec.prefix+"IsSubtype"],selectAccepts:cat[spec.prefix+"SelectAccepts"],resolveType:cat[spec.prefix+"ResolveType"]};return {source,snapshot,graph,catalog,product:spec.product};
}
test("neutral query variants validate",()=>expect(new Ajv({strict:true}).compile(schema)(vectors)).toBe(true));
for(const edition of ["IFC4","IFC2X3"] as const)for(const vector of vectors)test(`${edition} ${vector.variant} query matches private proof`,async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts"),{snapshot,graph,catalog,product}=await inputs(edition,vector.variant),before=structuredClone(snapshot),controller=new AbortController();
 const result=await queryEarlierProperties(graph,catalog,{product,requestId:"q1",revision:"r1"},()=>"r1",controller.signal,async()=>{});
 expect(result.requestId).toBe("q1");expect(result.revision).toBe("r1");expect(result.product).toBe(product);expect(result.truncated).toBe(false);
 const row=result.rows.find((row:any)=>row.property===9001n&&row.ownership.kind==="occurrence"&&row.ownership.relation===9003n);expect(row).toBeDefined();expect(row.editable).toBe(false);expect(row.value.kind).toBe(vector.kind);
 let proven=true;try{await provePrivateLabel(graph,catalog,{product,set:9002n,relation:9003n,property:9001n,revision:"r1"},()=>"r1",new AbortController().signal,async()=>{});}catch{proven=false;}
 expect(proven).toBe(vector.editable);expect(snapshot).toEqual(before);
});
test("stale revision and cancellation refuse at yielding boundary",async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts");
 for(const mode of ["revision","cancel"]){const {graph,catalog,product}=await inputs("IFC4");let stale=false,yields=0;const controller=new AbortController();
  await expect(queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r1"},()=>stale?"r2":"r1",controller.signal,async()=>{yields++;stale=mode==="revision";if(mode==="cancel")controller.abort();},()=>{}, {entities:1000000,work:4000000,depth:64,container:65536,rows:4096,text:1048576,chunk:1})).rejects.toThrow();expect(yields).toBe(1);
 }
});

for(const edition of ["IFC4","IFC2X3"] as const)test(`${edition} forged header refuses`,async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts"),{snapshot,graph,catalog,product}=await inputs(edition);
 const header=edition==="IFC4"?snapshot.header:snapshot.document.header;header.fileName[0]=edition==="IFC4"?{kind:"reference",value:9001n}:{kind:"ref",value:9001n};
 await expect(queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{})).rejects.toThrow("ifc.properties.header");
});
for(const edition of ["IFC4","IFC2X3"] as const)test(`${edition} occurrence and direct type-owned rows remain read-only`,async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts"),product=specs[edition].product,owner=edition==="IFC4"?"$":"#9014";
 const transform=(source:string)=>{const end=source.lastIndexOf("ENDSEC;");return source.slice(0,end)+`#9020=IFCRELDEFINESBYTYPE('0VVVVVVVVVVVVVVVVVVVVV',${owner},$,$,(#${product}),#9008);\n`+source.slice(end);};
 const {graph,catalog}=await inputs(edition,"type-owned",transform),request=(id:bigint)=>queryEarlierProperties(graph,catalog,{product:id,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{});
 const occurrence=await request(product),typeRows=occurrence.rows.filter(row=>row.ownership.kind==="type"&&row.property===9001n);expect(typeRows.length).toBe(1);expect(typeRows[0]!.ownership).toEqual({kind:"type",type:9008n,viaRelation:9020n});expect(typeRows[0]!.editable).toBe(false);
 const type=await request(9008n),direct=type.rows.find(row=>row.property===9001n);expect(direct?.ownership).toEqual({kind:"type",type:9008n});expect(direct?.editable).toBe(false);
});
for(const edition of ["IFC4","IFC2X3"] as const)test(`${edition} quantities remain visible without guessed real formatting`,async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts"),product=specs[edition].product,owner=edition==="IFC4"?"$":"#9014",formula=edition==="IFC4"?",$":"";
 const transform=(source:string)=>{const end=source.lastIndexOf("ENDSEC;");return source.slice(0,end)+`#9021=IFCQUANTITYLENGTH('Length',$,$,2.0${formula});\n#9022=IFCELEMENTQUANTITY('0WWWWWWWWWWWWWWWWWWWWW',${owner},'Qto',$,$,(#9021));\n#9023=IFCRELDEFINESBYPROPERTIES('0XXXXXXXXXXXXXXXXXXXXX',${owner},$,$,(#${product}),#9022);\n`+source.slice(end);};
 const {graph,catalog}=await inputs(edition,"private",transform),result=await queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{}),quantity=result.rows.find(row=>row.property===9021n);
 expect(quantity?.editable).toBe(false);expect(quantity?.name).toBe("Length");expect(quantity?.value.kind).toBe("unsupported");
});

test("one shared ownership pass handles many selected properties",async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts");
 const transform=(source:string)=>{const end=source.lastIndexOf("ENDSEC;"),rows=Array.from({length:100},(_,i)=>`#${10000+i}=IFCPROPERTYSINGLEVALUE('p${i}',$,IFCLABEL('v${i}'),$);\n`).join(""),extra=Array.from({length:100},(_,i)=>",#"+(10000+i)).join("");return (source.slice(0,end)+rows+source.slice(end)).replace("(#9001));",`(#9001${extra}));`);};
 const {graph,catalog,product}=await inputs("IFC4","private",transform);let work=0,yields=0;const result=await queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{yields++;},value=>{work=value;});
 const selected=result.rows.filter(row=>row.set===9002n);expect(selected.length).toBe(101);expect(selected.every(row=>!row.editable)).toBe(true);expect(yields).toBeGreaterThan(0);expect(work).toBeLessThan(5000);
});
test("borrowed source identity changes refuse at a checkpoint",async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts"),{graph:original,catalog,product}=await inputs("IFC4");let changed=false;
 const graph=new Proxy(original,{get(target,key){if(key==="sourceIdentity")return ()=>changed?{}:target.sourceIdentity();return Reflect.get(target,key,target);}});
 await expect(queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{changed=true;},()=>{},{entities:1000000,work:4000000,depth:64,container:65536,rows:4096,text:1048576,chunk:1})).rejects.toThrow("ifc.properties.stale");
});

test("request and bounds are captured before yielding",async()=>{
 const {queryEarlierProperties,DEFAULT_PROPERTY_QUERY_LIMITS}=await import("./ifc-earlier-property-query.ts"),{graph,catalog,product}=await inputs("IFC4");
 const request={product,requestId:"q",revision:"r"},limits={...DEFAULT_PROPERTY_QUERY_LIMITS,chunk:1};let changed=false;
 const result=await queryEarlierProperties(graph,catalog,request,()=>"r",new AbortController().signal,async()=>{if(!changed){changed=true;request.product=999n;request.requestId="other";request.revision="stale";limits.work=1;}},()=>{},limits);
 expect(changed).toBe(true);expect(result.product).toBe(product);expect(result.requestId).toBe("q");expect(result.revision).toBe("r");expect(result.rows.some(row=>row.property===9001n)).toBe(true);
});
test("query rejects expanded limits",async()=>{
 const {queryEarlierProperties,DEFAULT_PROPERTY_QUERY_LIMITS}=await import("./ifc-earlier-property-query.ts"),{graph,catalog,product}=await inputs("IFC4");
 await expect(queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{},()=>{},{...DEFAULT_PROPERTY_QUERY_LIMITS,chunk:257})).rejects.toThrow("ifc.properties.request");
});

test("read-only query retains reached identities independently of unrelated roster size",async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts");
 const transform=(source:string)=>{const end=source.lastIndexOf("ENDSEC;");return source.slice(0,end)+Array.from({length:2000},(_,i)=>`#${20000+i}=IFCPROPERTYSINGLEVALUE('unused',$,IFCLABEL('v'),$);\n`).join("")+source.slice(end);};
 const {graph,catalog,product}=await inputs("IFC4","private",transform);let maximum=0;
 const result=await queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{},(_work,_limit,retained)=>{maximum=Math.max(maximum,retained);});
 expect(maximum).toBeGreaterThan(0);expect(maximum).toBeLessThan(16);expect(result.rows.find(row=>row.property===9001n)?.editable).toBe(false);
});
test("duplicate reached ID refuses but unrelated duplicate does not create false authority",async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts");
 for(const [id,shouldFail] of [[9002,true],[98765,false]] as const){
  const {snapshot,graph,catalog,product}=await inputs("IFC4","private");
  const template=snapshot.entities.find((entity:any)=>entity.id===9002n);
  if(shouldFail)snapshot.entities.push(structuredClone(template));else{snapshot.entities.push({...structuredClone(template),id:98765n});snapshot.entities.push({...structuredClone(template),id:98765n});}
  const result=queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{});
  if(shouldFail)await expect(result).rejects.toThrow("ifc.properties.identity");else expect((await result).rows.every(row=>!row.editable)).toBe(true);
 }
});

test("row and text budgets refuse before materializing an oversized result",async()=>{
 const {queryEarlierProperties,DEFAULT_PROPERTY_QUERY_LIMITS}=await import("./ifc-earlier-property-query.ts");
 const transform=(source:string)=>{const end=source.lastIndexOf("ENDSEC;");return (source.slice(0,end)+"#9019=IFCPROPERTYSINGLEVALUE('Other',$,IFCLABEL('v'),$);\n"+source.slice(end)).replace("(#9001));","(#9001,#9019));");};
 const {graph,catalog,product}=await inputs("IFC4","private",transform),request={product,requestId:"q",revision:"r"};
 expect(new Ajv({strict:true}).compile(budgetSchema)(budgets)).toBe(true);
 for(const row of budgets)await expect(queryEarlierProperties(graph,catalog,request,()=>"r",new AbortController().signal,async()=>{},()=>{},{...DEFAULT_PROPERTY_QUERY_LIMITS,[row.scenario]:row.limit})).rejects.toThrow(row.expected);
});

test("long unsupported typed keywords are never case-folded",async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts");
 const {graph:original,catalog,product}=await inputs("IFC4");
 const values=new Proxy(original.values,{get(target,key){if(key==="typed")return (value:any)=>{const typed=target.typed(value);return typed?{...typed,name:"X".repeat(100000)}:typed;};return Reflect.get(target,key,target);}});
 const graph=new Proxy(original,{get(target,key){if(key==="values")return values;return Reflect.get(target,key,target);}});
 const uppercase=String.prototype.toUpperCase;
 String.prototype.toUpperCase=function(){if(this.length>64)throw Error("unbounded case-fold");return uppercase.call(this);};
 try{const result=await queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{});expect(result.rows[0]?.value.kind).toBe("unsupported");}
 finally{String.prototype.toUpperCase=uppercase;}
});

test("long reached entity names are refused before catalog case-folding",async()=>{
 const {queryEarlierProperties}=await import("./ifc-earlier-property-query.ts"),{graph:original,catalog,product}=await inputs("IFC4");
 const graph=new Proxy(original,{get(target,key){if(key==="entity")return (index:number)=>{const entity=target.entity(index);return entity?.id===product?{...entity,name:"X".repeat(100000)}:entity;};return Reflect.get(target,key,target);}});
 const uppercase=String.prototype.toUpperCase;
 String.prototype.toUpperCase=function(){if(this.length>64)throw Error("unbounded case-fold");return uppercase.call(this);};
 try{await expect(queryEarlierProperties(graph,catalog,{product,requestId:"q",revision:"r"},()=>"r",new AbortController().signal,async()=>{})).rejects.toThrow("ifc.properties.product");}
 finally{String.prototype.toUpperCase=uppercase;}
});
