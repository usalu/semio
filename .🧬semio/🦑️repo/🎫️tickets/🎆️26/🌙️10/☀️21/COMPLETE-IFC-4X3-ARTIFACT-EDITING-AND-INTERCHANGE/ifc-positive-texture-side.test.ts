/** 🧪 Compares viewer winding, 3D normals and real clipping without browser rendering. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import {Matrix4,Triangle,Vector3} from "three";
import {positiveTextureSide} from "./ifc-positive-texture-side.ts";
import {previewProjection} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import {clipSectionTriangle} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/section.ts";
import {parseIfc4x3Step,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import cases from "./ifc-positive-texture-side-cases.json";
import schema from "./ifc-positive-texture-side.schema.json";
type Point=[number,number,number];type Triple=[Point,Point,Point];
const project=previewProjection({camera:cases.camera,view:{center:cases.view.center as Point,radius:cases.view.radius},...cases.viewport}).project;
const classify=(source:Triple,fragment:Triple=source,verified=true)=>positiveTextureSide({source,fragment,projected:fragment.map(project) as Triple,camera:cases.camera,verifiedPositiveWinding:verified,verifiedFragment:true,verifiedProjection:true});
const normal=(p:Triple)=>new Triangle(...p.map(v=>new Vector3(...v)) as [Vector3,Vector3,Vector3]).getNormal(new Vector3());
test("front, back, edge-on and verified-winding refusal agree with Three.js",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const row of cases.triangles){const p=row.points as Triple;expect(String(classify(p))).toBe(row.expected);const dot=normal(p).dot(new Vector3(0,1,0));expect(Math.sign(dot)).toBe(row.expected==="positive"?1:row.expected==="negative"?-1:0)}
 const front=cases.triangles[0]!.points as Triple;expect(classify(front,front,false)).toBe("indeterminate");
 const mirror=new Matrix4().makeScale(-1,1,1),raw=front.map(p=>new Vector3(...p).applyMatrix4(mirror).toArray()) as Triple;expect(classify(raw)).toBe("negative");const corrected=[raw[0],raw[2],raw[1]] as Triple;expect(classify(corrected)).toBe("positive");expect(normal(corrected).dot(new Vector3(0,1,0))).toBeGreaterThan(0);
});
test("actual section clips preserve orientation; reversed and ill-conditioned data fail closed",()=>{
 const source=cases.triangles[0]!.points as Triple,clipped=clipSectionTriangle(source,{axis:"x",side:"positive",offset:-.5});expect(clipped).toHaveLength(2);
 for(const tri of clipped){const fragment=tri.map(v=>v.position) as Triple;expect(normal(fragment).dot(normal(source))).toBeGreaterThan(.999999999);expect(classify(source,fragment)).toBe("positive");for(const v of tri){const ref=new Vector3();v.barycentric.forEach((weight,i)=>ref.addScaledVector(new Vector3(...source[i]!),weight));expect(ref.distanceTo(new Vector3(...v.position))).toBeLessThan(1e-14)}}
 const reverse=[source[0],source[2],source[1]] as Triple;expect(classify(source,reverse)).toBe("indeterminate");
 expect(classify([[0,0,0],[1e-300,0,0],[0,0,1]])).toBe("indeterminate");expect(classify([[0,0,0],[Infinity,0,0],[0,0,1]])).toBe("indeterminate");
});
test("original boiler authored normals agree with source triangle winding",async()=>{
 const p=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/tessellation-with-pixel-texture.ifc"),snapshot=await parseIfc4x3Step(await Bun.file(p).text()),graph=new Map(snapshot.entities.map(e=>[e.id,e])),mesh=graph.get(48n)!,pointList=graph.get(49n)!,style=graph.get(52n)!;
 expect(style.args[1]).toEqual({kind:"enum",value:"POSITIVE"});expect(mesh.args[2]).toEqual({kind:"enum",value:"T"});
 const rows=(v:any)=>v.value.map((row:any)=>row.value.map(ifcNumber)),positions=rows(pointList.args[0]),normals=rows(mesh.args[1]),triangles=(mesh.args[3] as any).value.map((row:any)=>row.value.map((v:any)=>Number(v.value)-1));expect(triangles).toHaveLength(64);
 for(const ids of triangles){const tri=ids.map((i:number)=>positions[i]) as Triple,n=normal(tri);for(const index of ids)expect(n.dot(new Vector3(...normals[index] as Point))).toBeGreaterThan(0)}
 const typeRoot=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),{previewIfc4x3Type}=await import(typeRoot+"/🚪️io/type-preview.ts"),result=await previewIfc4x3Type(snapshot,43n),view=result.artifact?.find((m:any)=>m.entityId===48n);expect(view).toBeDefined();expect(view.indices).toHaveLength(192);
 for(let i=0;i<view.indices.length;i+=3){const p=view.indices.slice(i,i+3).map((id:number)=>view.positions[id]) as Triple,n=normal(p);for(let j=0;j<3;j++)expect(n.dot(new Vector3(...view.normals[view.normalIndices[i+j]] as Point))).toBeGreaterThan(0)}

});

test("diverse view directions agree with an independent 3D normal oracle",()=>{
 const source=cases.triangles[0]!.points as Triple,n=normal(source);
 for(let y=-4;y<=4;y++)for(let p=-4;p<=4;p++){
  const camera={...cases.camera,yaw:y*.29,pitch:p*.17},projection=previewProjection({camera,view:{center:cases.view.center as Point,radius:cases.view.radius},...cases.viewport}).project;
  const direction=new Vector3(Math.sin(camera.yaw)*Math.cos(camera.pitch),Math.cos(camera.yaw)*Math.cos(camera.pitch),Math.sin(camera.pitch)),dot=n.dot(direction);
  if(Math.abs(dot)<1e-10)continue;
  const actual=positiveTextureSide({source,fragment:source,projected:source.map(projection) as Triple,camera,verifiedPositiveWinding:true,verifiedFragment:true,verifiedProjection:true});expect(actual).toBe(dot>0?"positive":"negative");
 }
 const projected=source.map(project) as Triple,base={source,fragment:source,projected,camera:cases.camera,verifiedPositiveWinding:true,verifiedFragment:true,verifiedProjection:true};
 expect(positiveTextureSide({...base,verifiedPositiveWinding:1 as unknown as boolean})).toBe("indeterminate");expect(positiveTextureSide({...base,verifiedFragment:false})).toBe("indeterminate");expect(positiveTextureSide({...base,verifiedProjection:false})).toBe("indeterminate");
 expect(positiveTextureSide({...base,projected:[projected[0],projected[2],projected[1]]})).toBe("indeterminate");
 expect(positiveTextureSide({...base,camera:{...cases.camera,zoom:0}})).toBe("indeterminate");
});

test("reflected mapped type currently publishes triangle winding opposite its transformed authored normals",async()=>{
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),original=await Bun.file(resolve(root,"🧪️fixtures/official/tessellation-with-pixel-texture.ifc")).text();
 const prior="#46= IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));",next="#46= IFCSHAPEREPRESENTATION(#2,'Body','MappedRepresentation',(#1005));";expect(original.split(prior)).toHaveLength(2);
 const tail="ENDSEC;\r\n\r\nEND-ISO-10303-21;",added=["#1001= IFCREPRESENTATIONMAP(#45,#1002);","#1002= IFCSHAPEREPRESENTATION(#2,'Body','Tessellation',(#48));","#1003= IFCDIRECTION((0.,-1.,0.));","#1004= IFCCARTESIANTRANSFORMATIONOPERATOR3D($,#1003,#47,1.,$);","#1005= IFCMAPPEDITEM(#1001,#1004);"].join("\r\n");
 expect(original.split(tail)).toHaveLength(2);const source=original.replace(prior,next).replace(tail,added+"\r\n"+tail),snapshot=await parseIfc4x3Step(source),{previewIfc4x3Type,resolveIfc4x3TypeRepresentations}=await import(root+"/🚪️io/type-preview.ts"),leaves=await resolveIfc4x3TypeRepresentations(snapshot,43n),leaf=leaves.artifact?.find((x:any)=>x.entityId===48n);expect(leaf).toBeDefined();
 const matrix=new Matrix4().fromArray(leaf.frame);expect(matrix.determinant()).toBeLessThan(0);
 const result=await previewIfc4x3Type(snapshot,43n),mesh=result.artifact?.find((x:any)=>x.entityId===48n);expect(mesh).toBeDefined();expect(mesh.indices).toHaveLength(192);
 for(let i=0;i<mesh.indices.length;i+=3){const p=mesh.indices.slice(i,i+3).map((id:number)=>mesh.positions[id]) as Triple,n=normal(p);for(let j=0;j<3;j++)expect(n.dot(new Vector3(...mesh.normals[mesh.normalIndices[i+j]] as Point))).toBeLessThan(0)}
});
