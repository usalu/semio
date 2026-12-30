import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const source=await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/sectioned-solid-horizontal.ifc")).arrayBuffer();
assert.equal(createHash("sha256").update(new Uint8Array(source)).digest("hex"),"89a424cc27f58130d40642b369b93a9b5fb04df2804f1f52ec3fac457f34c025");
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const m=api.OpenModel(new Uint8Array(source));try{
 const rings=api.GetAllCrossSections3D(m)[0].curves;assert.equal(rings.length,15);
 const startX=300/Math.sqrt(1+1e-6),start=[startX,-4,150-0.001*startX];
 const remainder=600-450.000218741065-100.00001881,u=550+remainder*0.999999901234583,z=149.522222225005+remainder*0.000444444400554072,phase=(u-550)/500,heading=-0.15-phase;
 const center=[549.662851380011+500*(Math.sin(0.15+phase)-Math.sin(0.15)),-7.48795505445+500*(Math.cos(0.15+phase)-Math.cos(0.15)),z];
 const end=[center[0]+4*Math.sin(heading),center[1]-4*Math.cos(heading),z],a=rings[0].points[0],b=rings.at(-1).points[0],d=rings.at(-1).points[3];
 const delta=(p:any,v:number[])=>[p.x-v[0],p.y-v[1],p.z-v[2]],firstDelta=delta(a,start),endDelta=delta(b,end),normalAngle=Math.atan2(-(d.x-b.x),d.y-b.y);
 console.log(JSON.stringify({rings:rings.length,start,webStart:a,firstDelta,end,webEnd:b,endDelta,endError:Math.hypot(...endDelta),center,heading,webTopEdgeHeading:normalAngle,headingDifference:normalAngle-heading}));
 assert.ok(Math.hypot(...firstDelta)<1e-6);assert.ok(Math.hypot(...endDelta)>0.3);assert.ok(Math.abs(normalAngle-heading)>0.008);
}finally{api.CloseModel(m);api.Dispose()}
