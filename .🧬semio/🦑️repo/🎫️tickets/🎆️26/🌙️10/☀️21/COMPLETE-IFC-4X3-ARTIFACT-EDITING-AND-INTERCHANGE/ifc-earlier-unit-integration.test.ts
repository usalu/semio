import {expect,test} from 'bun:test';
import {resolve} from 'node:path';
if(process.env.IFC_EARLIER_UNIT_OVERLAY==='1')(await import('./ifc-earlier-unit-overlay.ts')).register();
const dir=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base');
const {decodeIfc2x3}=await import(dir+'/🚪️io/🟦️.ts'),{Ifc2x3NameOwner}=await import(dir+'/🚪️io/🪟️details/name-owner.ts');
const source=await Bun.file(dir+'/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc').text();
async function units(text:string){const owner=new Ifc2x3NameOwner(decodeIfc2x3(text));return (await owner.readProperties(owner.revision,44n,'units',()=>{})).rows.filter(x=>[53n,54n,55n].includes(x.property));}
test('real owner resolves three project SI units',async()=>{const rows=await units(source);expect(rows.map(x=>x.value.kind==='quantity'&&x.value.unit)).toEqual([{kind:'resolved',id:17n,via:'project',dimension:'volume',scale10:0},{kind:'resolved',id:15n,via:'project',dimension:'length',scale10:-3},{kind:'resolved',id:16n,via:'project',dimension:'area',scale10:0}]);});
test('explicit valid unit wins; ambiguous project remains unresolved',async()=>{
 const explicit=source.replace("#54=IFCQUANTITYLENGTH('Depth',$,$,250.);","#54=IFCQUANTITYLENGTH('Depth',$,#15,250.);");
 const a=await units(explicit);expect(a[1]!.value.kind==='quantity'&&a[1]!.value.unit).toEqual({kind:'resolved',id:15n,via:'explicit',dimension:'length',scale10:-3});
 const ambiguous=source.replace('#14=IFCUNITASSIGNMENT((#15,#16,#17));','#14=IFCUNITASSIGNMENT((#15,#16,#17,#999999));').replace('#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);','#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n#999999=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);');
 const b=await units(ambiguous);expect(b[1]!.value.kind==='quantity'&&b[1]!.value.unit).toEqual({kind:'project'});
 const missing=source.replace('#14=IFCUNITASSIGNMENT((#15,#16,#17));','#14=IFCUNITASSIGNMENT((#16,#17));');
 const c=await units(missing);expect(c[1]!.value.kind==='quantity'&&c[1]!.value.unit).toEqual({kind:'project'});
 const mismatch=source.replace("#54=IFCQUANTITYLENGTH('Depth',$,$,250.);","#54=IFCQUANTITYLENGTH('Depth',$,#16,250.);");
 const d=await units(mismatch);expect(d[1]!.value.kind==='quantity'&&d[1]!.value.unit).toEqual({kind:'explicit',id:16n});
});
test('work limit and stale revision fence cover the extra unit index',async()=>{
 const {Ifc2x3GeometryGraph}=await import(dir+'/🧬️schema/📐️geometry/📖️reader/🟦️.ts'),cat=await import(dir+'/🧬️schema/📚️catalog/🟦️.ts');
 const {queryEarlierProperties,DEFAULT_PROPERTY_QUERY_LIMITS}=await import(resolve(dir,'../../../../🔎️details/✏️edit/earlier_property_query.ts'));
 const create=()=>{const snapshot=decodeIfc2x3(source),base=new Ifc2x3GeometryGraph(snapshot.document);return Object.assign(base,{header:()=>snapshot.document.header,values:{...base.values,decimal:(v:any)=>v?.kind==='real'?'1e0':undefined}})};
 const catalog={attributes:cat.ifc2x3AttributeDeclarations,subtype:cat.ifc2x3IsSubtype},request={product:44n,requestId:'q',revision:'r'},signal=new AbortController().signal;
 const graph=create(),entity=graph.entity.bind(graph);let calls=0;graph.entity=(i:number)=>{calls++;return entity(i)};
 await queryEarlierProperties(graph,catalog,request,()=> 'r',signal,async()=>{});const total=calls;expect(total).toBeGreaterThan(graph.length);
 calls=0;let current='r';await expect(queryEarlierProperties(graph,catalog,request,()=>current,signal,async()=>{},()=>{if(calls>total-100)current='changed'})).rejects.toThrow('ifc.properties.stale');expect(calls).toBeGreaterThan(total-100);
 await expect(queryEarlierProperties(create(),catalog,request,()=> 'r',signal,async()=>{},()=>{},{...DEFAULT_PROPERTY_QUERY_LIMITS,work:32,chunk:1})).rejects.toThrow('ifc.properties.limit');
});
