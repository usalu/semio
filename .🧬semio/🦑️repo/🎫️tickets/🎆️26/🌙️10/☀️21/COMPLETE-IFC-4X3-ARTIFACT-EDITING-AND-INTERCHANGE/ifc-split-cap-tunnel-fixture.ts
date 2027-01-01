/** 🛠️ Builds a genus-one IFC tube with independently authored quadrilateral cap faces. */
import assert from "node:assert/strict";
import {makeInnerBoundShellFixture} from "./ifc-inner-bound-shell-fixture.ts";
import vectors from "./ifc-split-cap-tunnel-cases.json";

export async function makeSplitCapTunnelFixture(omitCap=false){
 const initial=await makeInnerBoundShellFixture(),lines:string[]=[];
 const ref=(id:number)=>"#"+id;
 const record=(id:number,text:string)=>{lines.push(ref(id)+"="+text+";");return ref(id);};
 const sourceEdges=new Map<string,number>();
 const edgeKey=(a:number,b:number)=>Math.min(a,b)+":"+Math.max(a,b);
 for(const row of initial.matchAll(/^#(72\d\d)=IFCEDGECURVE\(#(71\d\d),#(71\d\d),#[0-9]+,\.T\.\);$/gmu)){
  sourceEdges.set(edgeKey(Number(row[2])-7100,Number(row[3])-7100),Number(row[1]));
 }
 const faces:string[]=[];
 for(const [index,ring] of vectors.caps.entries()){
  const id=9320+index*8,plane=index<vectors.caps.length/2?"#7421":"#7445";
  const oriented=ring.map((from,i)=>{
   const to=ring[(i+1)%ring.length]!,key=edgeKey(from,to);
   let edge=sourceEdges.get(key);
   if(edge===undefined){
    const lower=Math.min(from,to),upper=Math.max(from,to);
    edge=9500+2*sourceEdges.size;
    const curve=record(edge+1,"IFCPOLYLINE(("+ref(7000+lower)+","+ref(7000+upper)+"))");
    record(edge,"IFCEDGECURVE("+ref(7100+lower)+","+ref(7100+upper)+","+curve+",.T.)");
    sourceEdges.set(key,edge);
   }
   return record(id+i,"IFCORIENTEDEDGE(*,*,"+ref(edge)+",."+(from<to?"T":"F")+".)");
  });
  const loop=record(id+4,"IFCEDGELOOP(("+oriented.join(",")+"))");
  const bound=record(id+5,"IFCFACEOUTERBOUND("+loop+",.T.)");
  faces.push(record(id+6,"IFCADVANCEDFACE(("+bound+"),"+plane+",.T.)"));
 }
 if(omitCap)faces.pop();
 const anchor="#2601=IFCCLOSEDSHELL((#7422,#7446,";
 assert.equal(initial.split(anchor).length,2);
 const source=initial.replace(anchor,"#2601=IFCCLOSEDSHELL(("+faces.join(",")+",");
 const end=source.lastIndexOf("ENDSEC;");
 assert.ok(end>0);
 return source.slice(0,end)+lines.join("\n")+"\n"+source.slice(end);
}
