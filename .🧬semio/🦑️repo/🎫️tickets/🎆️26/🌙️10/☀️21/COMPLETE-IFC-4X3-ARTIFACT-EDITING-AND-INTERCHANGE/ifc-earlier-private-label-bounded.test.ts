import { register } from "./ifc-earlier-private-label-bounded-shadow.ts";
register();
await import("./ifc-earlier-private-label.test.ts");

import { test,expect } from "bun:test";
import { resolve } from "node:path";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";
const {provePrivateLabel}=await import("./ifc-earlier-private-label-core.ts");
test("bounded index refuses invalid u64 and excessive collisions",async()=>{
 const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any"),io=await import(resolve(base,"🚪️io/🟦️.ts")),r=await import(resolve(base,"🧬️schema/📐️geometry/📖️reader/🟦️.ts")),c=await import(resolve(base,"🧬️schema/📚️catalog/🟦️.ts"));
 const snapshot=io.decodeIfc4(await makeFixture("IFC4")),g=Object.assign(new r.Ifc4GeometryGraph(snapshot),{header:()=>snapshot.header}),catalog={attributes:c.ifc4AttributeDeclarations,subtype:c.ifc4IsSubtype,selectAccepts:c.ifc4SelectAccepts,resolveType:c.ifc4ResolveType},request={product:30n,set:9002n,relation:9003n,property:9001n,revision:"r1"},signal=new AbortController().signal;
 const invalid=new Proxy(g,{get(t,k){if(k==="entity")return(i:number)=>i===0?{...t.entity(i),id:18446744073709551616n}:t.entity(i);return Reflect.get(t,k,t);}});
 await expect(provePrivateLabel(invalid,catalog,request,()=>"r1",signal,async()=>{})).rejects.toThrow("ifc.label.identity");
 const length=g.length+130;let capacity=1;while(capacity<length*2)capacity*=2;
 const colliding=new Proxy(g,{get(t,k){if(k==="length")return length;if(k==="entity")return(i:number)=>i<t.length?t.entity(i):{id:BigInt(capacity)*BigInt(i-t.length+10000)+1n,name:"IFCPROPERTYSINGLEVALUE",args:[],constituentCount:1};if(k==="constituent")return(i:number,j:number)=>i<t.length?t.constituent(i,j):{name:"IFCPROPERTYSINGLEVALUE",args:[]};return Reflect.get(t,k,t);}});
 await expect(provePrivateLabel(colliding,catalog,request,()=>"r1",signal,async()=>{})).rejects.toThrow("ifc.label.capacity");
});

test("mutation ceiling admits below boundary and refuses above without scanning",async()=>{
 const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any"),io=await import(resolve(base,"🚪️io/🟦️.ts")),r=await import(resolve(base,"🧬️schema/📐️geometry/📖️reader/🟦️.ts")),c=await import(resolve(base,"🧬️schema/📚️catalog/🟦️.ts"));
 const snapshot=io.decodeIfc4(await makeFixture("IFC4")),g=Object.assign(new r.Ifc4GeometryGraph(snapshot),{header:()=>snapshot.header}),catalog={attributes:c.ifc4AttributeDeclarations,subtype:c.ifc4IsSubtype,selectAccepts:c.ifc4SelectAccepts,resolveType:c.ifc4ResolveType},request={product:30n,set:9002n,relation:9003n,property:9001n,revision:"r1"},signal=new AbortController().signal;
 const fake=(length:number)=>new Proxy(g,{get(t,k){if(k==="length")return length;if(k==="entity")return(i:number)=>i<t.length?t.entity(i):{id:1000000n+BigInt(i),name:"IFCPROPERTYSINGLEVALUE",args:[],constituentCount:1};if(k==="constituent")return(i:number,j:number)=>i<t.length?t.constituent(i,j):{name:"IFCPROPERTYSINGLEVALUE",args:[]};return Reflect.get(t,k,t);}});
 const under=await provePrivateLabel(fake(131071),catalog,request,()=>"r1",signal,async()=>{});expect(under.value).toBe("Reference A");
 await expect(provePrivateLabel(fake(131073),catalog,request,()=>"r1",signal,async()=>{})).rejects.toThrow("ifc.label.capacity");
});
