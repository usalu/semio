/** 📦 Builds one synthetic authored six-face box as in-memory STEP. */
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import {parseIfc4x3Step,writeIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {resolve} from "node:path";
const ref=(value:bigint)=>({kind:"reference" as const,value}),agg=(value:any[])=>({kind:"aggregate" as const,value}),text=(value:string)=>({kind:"string" as const,value});
/** 🧱 Creates six connected AdvancedFaces without asserting full IFC conformance. */
export async function makeAuthoredBox(){
 const snap=await parseIfc4x3Step((await makeIfcTexturePreviewFixture({placed:true})).toString()),neutral=(await Bun.file(resolve(import.meta.dirname,"ifc-authored-rectangle-second.ifc")).text()).replaceAll("((1.4,","((1.,");
 const part=await parseIfc4x3Step(neutral);snap.entities.push(...part.entities.filter(e=>e.id>=101n&&e.id<=173n));const shape=snap.entities.find(e=>e.id===46n)!;shape.args[2]=text("AdvancedBrep");shape.args[3]=agg([ref(2000n)]);
 const lines:string[]=[],add=(id:number,value:string)=>lines.push("#"+id+"="+value+";"),points=[[0,2,-1],[0,5,-1],[0,5,1],[0,2,1]],top=[101,102,108,107];
 for(let i=0;i<4;i++){add(300+i,"IFCCARTESIANPOINT(("+points[i]!.join(". ,")+".))");add(310+i,"IFCVERTEXPOINT(#"+(300+i)+")")}
 for(let i=0;i<8;i++){const a=i<4?300+i:300+i-4,b=i<4?top[i]!:300+(i-4+1)%4,v1=310+(i%4),v2=i<4?[120,121,123,122][i]!:310+(i-4+1)%4;add(340+i,"IFCPOLYLINE((#"+a+",#"+b+"))");add(320+i,"IFCEDGECURVE(#"+v1+",#"+v2+",#"+(340+i)+",.T.)")}
 const faces=[
  {normal:[0,-1,0],ref:[0,0,1],origin:101,edges:[[153,1],[323,0],[327,1],[320,1]]},
  {normal:[0,1,0],ref:[0,0,1],origin:102,edges:[[321,0],[325,1],[322,1],[151,0]]},
  {normal:[0,0,-1],ref:[1,0,0],origin:101,edges:[[320,0],[324,1],[321,1],[150,0]]},
  {normal:[0,0,1],ref:[1,0,0],origin:107,edges:[[152,0],[322,0],[326,1],[323,1]]},
  {normal:[-1,0,0],ref:[0,1,0],origin:300,edges:[[327,0],[326,0],[325,0],[324,0]]}
 ];
 const real=(v:number[])=>v.map(n=>n+".").join(",");
 for(let i=0;i<5;i++){const f=faces[i]!,base=600+i*10;for(let j=0;j<4;j++)add(base+j,"IFCORIENTEDEDGE(*,*,#"+f.edges[j]![0]+",."+(f.edges[j]![1]?"T":"F")+".)");add(base+4,"IFCEDGELOOP(("+[0,1,2,3].map(j=>"#"+(base+j)).join(",")+"))");add(base+5,"IFCFACEOUTERBOUND(#"+(base+4)+",.T.)");add(base+6,"IFCDIRECTION(("+real(f.normal)+"))");add(base+7,"IFCDIRECTION(("+real(f.ref)+"))");add(base+8,"IFCAXIS2PLACEMENT3D(#"+f.origin+",#"+(base+6)+",#"+(base+7)+")");add(base+9,"IFCPLANE(#"+(base+8)+")");add(700+i,"IFCADVANCEDFACE((#"+(base+5)+"),#"+(base+9)+",.T.)")}
 add(2000,"IFCADVANCEDBREP(#2001)");add(2001,"IFCCLOSEDSHELL((#172,#700,#701,#702,#703,#704))");
 shape.args[2]=text("Tessellation");shape.args[3]=agg([ref(48n)]);const base=await writeIfc4x3Step(snap),at=base.lastIndexOf("ENDSEC;");if(at<0)throw Error("box.end");const combined=await parseIfc4x3Step(base.slice(0,at)+lines.join("\n")+"\n"+base.slice(at)),finalShape=combined.entities.find(e=>e.id===46n)!;finalShape.args[2]=text("AdvancedBrep");finalShape.args[3]=agg([ref(2000n)]);return writeIfc4x3Step(combined);
}
