/** 🧰 Uses one explicitly concave native face for each cap of the closed IFC L-prism. */
import assert from "node:assert/strict";
import {makeReentrantShellFixture} from "./ifc-reentrant-shell-fixture.ts";

export async function makeConcaveFaceShellFixture(){
 const previous=await makeReentrantShellFixture();
 const capRefs="(#6412,#6428,#6444,#6460,";
 assert.equal(previous.split(capRefs).length,2);
 const source=previous.replace(capRefs,"(#6702,#6705,");
 const statements=[
  "#6700=IFCEDGELOOP((#6400,#6416,#6417,#6418,#6402,#6403,#6404));",
  "#6701=IFCFACEOUTERBOUND(#6700,.T.);",
  "#6702=IFCADVANCEDFACE((#6701),#6411,.T.);",
  "#6703=IFCEDGELOOP((#6432,#6433,#6434,#6449,#6450,#6451,#6436));",
  "#6704=IFCFACEOUTERBOUND(#6703,.T.);",
  "#6705=IFCADVANCEDFACE((#6704),#6443,.T.);",
 ];
 const at=source.lastIndexOf("ENDSEC;");
 assert.ok(at>0);
 return source.slice(0,at)+statements.join("\n")+"\n"+source.slice(at);
}

/** 🧰 Authors a cap with a proper crossing between two nonadjacent edges. */
export async function makeCrossedCapFixture(){
 const previous=await makeConcaveFaceShellFixture(),ring=[7,9,8,11,12],rows:string[]=[],oriented:string[]=[];
 for(const [index,from] of ring.entries()){
  const to=ring[(index+1)%ring.length]!,base=6750+index*3;
  rows.push(
   "#"+base+"=IFCPOLYLINE((#"+(6000+from)+",#"+(6000+to)+"));",
   "#"+(base+1)+"=IFCEDGECURVE(#"+(6100+from)+",#"+(6100+to)+",#"+base+",.T.);",
   "#"+(base+2)+"=IFCORIENTEDEDGE(*,*,#"+(base+1)+",.T.);");
  oriented.push("#"+(base+2));
 }
 rows.push("#6765=IFCEDGELOOP(("+oriented.join(",")+"));",
  "#6766=IFCFACEOUTERBOUND(#6765,.T.);",
  "#6767=IFCADVANCEDFACE((#6766),#6443,.T.);");
 assert.equal(previous.split("(#6702,#6705,").length,2);
 const changed=previous.replace("(#6702,#6705,","(#6767,#6702,");
 const at=changed.lastIndexOf("ENDSEC;");
 assert.ok(at>0);
 return changed.slice(0,at)+rows.join("\n")+"\n"+changed.slice(at);
}

/** 🧰 Applies a unit-determinant shear to the faces, coordinates and authored directions. */
export async function makeObliqueConcaveFaceShellFixture(){
 const previous=await makeConcaveFaceShellFixture();
 const pointIds=new Set(Array.from({length:14},(_,i)=>6000+i));
 const normalIds=new Set(Array.from({length:11},(_,i)=>6408+16*i));
 const tangentIds=new Set(Array.from({length:11},(_,i)=>6409+16*i));
 const found=new Set<number>();
 const source=previous.replace(/^#([0-9]+)=(IFCCARTESIANPOINT|IFCDIRECTION)\(\( *(-?[0-9]+)\., *(-?[0-9]+)\., *(-?[0-9]+)\. *\)\);$/gmu,(row,id:string,type:string,a:string,b:string,c:string)=>{
  const key=Number(id),[x,y,z]=[Number(a),Number(b),Number(c)];
  if(!pointIds.has(key)&&!normalIds.has(key)&&!tangentIds.has(key))return row;
  found.add(key);
  const values=normalIds.has(key)?[x!-z!,-x!+y!+z!,z!]:[x!+y!,y!,z!+x!];
  return "#"+id+"="+type+"(("+values.map(v=>v+".").join(",")+"));";
 });
 assert.equal(found.size,pointIds.size+normalIds.size+tangentIds.size);
 return source;
}
