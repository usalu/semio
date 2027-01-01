/** 🎨 Resolves complete authored face colors in certified triangle order. */
import type {IfcGeometryGraph,IfcTriangleMesh} from "../geometry.ts";
import type {IfcRgba} from "./style.ts";

type Appearance = Pick<IfcTriangleMesh,"rgba"|"faceRgba">;
type Certificate = {faces:readonly bigint[];triangleFaces:readonly bigint[];triangles:readonly unknown[];shell:bigint;voidShells?:readonly bigint[]};

/** 🪪 Admits a single shell style or a complete set of independently styled faces. */
export function certifiedSolidAppearance(graph:IfcGeometryGraph,item:bigint,proof:Certificate,owners:bigint[],direct:boolean):Appearance|undefined{
 const indexed=(id:bigint)=>!graph.indexedColoursFor(id).next().done;
 if(owners.some(id=>graph.directStyle(id).kind!=="none"||indexed(id))||
    [proof.shell,...proof.voidShells??[]].some(id=>graph.directStyle(id).kind!=="none"||indexed(id))||indexed(item))return;
 const body=graph.directStyle(item);
 if(body.kind==="unsupported")return;
 const palette=new Map<bigint,IfcRgba>();
 for(const face of proof.faces){
  const style=graph.directStyle(face);
  if(style.kind==="unsupported"||indexed(face))return;
  if(style.kind==="color")palette.set(face,style.rgba);
 }
 if(!palette.size)return body.kind==="color"?(direct?{rgba:body.rgba}:undefined):{};
 if(!direct||body.kind!=="none"||palette.size!==proof.faces.length||proof.triangleFaces.length!==proof.triangles.length)return;
 const faceRgba:IfcRgba[]=[];
 for(const face of proof.triangleFaces){
  const color=palette.get(face);
  if(!color)return;
  faceRgba.push(color);
 }
 return {faceRgba};
}

/** 📏 Counts the same mesh values as the ordinary geometry publisher. */
export function certifiedMeshValues(mesh:IfcTriangleMesh){
 return mesh.positions.length*3+mesh.indices.length+(mesh.normals?.length??0)*3+(mesh.normalIndices?.length??0)+(mesh.faceRgba?.length??0)*4;
}
