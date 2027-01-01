/** 🎨 Exercises source-bound positive texture painting through the native projection and painter. */
import {positiveTexturePixels,type PositiveTextureOwner} from "./ifc-positive-preview-proof.ts";
import {positiveFrameClassifier} from "./ifc-positive-frame-classifier.ts";
import type {IfcTypePreviewMesh} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import {drawPreview,paintPreviewFaces,previewOriginalMesh,previewProjection,type PreviewFace,type Point,type ViewTexture} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import {clipSectionTriangle} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/section.ts";

type Frame=Parameters<typeof drawPreview>[1];
type UV=[number,number];
const same=(a:ArrayLike<number>,b:ArrayLike<number>)=>a.length===b.length&&Array.from(a).every((v,i)=>v===b[i]);

/** 🔒 Creates a private retained frame; every repaint revalidates the original owner, frame, pixels and UV. */
export function positivePainterExperiment(context:CanvasRenderingContext2D,frame:Frame,mesh:IfcTypePreviewMesh,owner:PositiveTextureOwner,isCurrent:()=>boolean){
 if(frame.pickIndex||frame.view.meshes.length!==1||frame.view.meshes[0]!==mesh||frame.wireframe)return;
 const payload=positiveTexturePixels(owner,mesh),classify=positiveFrameClassifier(owner,mesh,owner.textureMapId,owner.textureId,frame,isCurrent);
 if(!payload||!classify)return;
 const canvas=document.createElement("canvas");canvas.width=payload.width;canvas.height=payload.height;
 const pixels=canvas.getContext("2d");if(!pixels)return;
 const image=pixels.createImageData(payload.width,payload.height);image.data.set(payload.rgba);pixels.putImageData(image,0,0);
 const corners=payload.corners.map(([u,v])=>[u*payload.width,v*payload.height] as UV);
 const texture:ViewTexture={image:canvas,corners};
 const nativeFrame:Frame={...frame,retainSourceVertices:true,view:{...frame.view,textures:new Map([[mesh,texture]])}};
 const project=previewProjection(frame).project;
 let captured:PreviewFace[]|undefined;
 const iterator=drawPreview(context,nativeFrame,false,project,function*(faces){captured=faces;yield -1;});
 for(let next=iterator.next();!next.done;next=iterator.next())if(next.value===-1)break;
 iterator.return([]);if(!captured)return;
 const faces=captured,ratio=frame.pixelRatio,selected=frame.selected,edges=frame.surfaceEdges,view=frame.view,meshes=frame.view.meshes;
 let valid=true;
 const current=()=>{
  if(!valid)return false;
  try {valid=frame.view===view&&frame.view.meshes===meshes&&meshes.length===1&&meshes[0]===mesh&&frame.pixelRatio===ratio&&frame.selected===selected&&frame.surfaceEdges===edges&&!frame.wireframe&&canvas.width===payload.width&&canvas.height===payload.height&&same(pixels.getImageData(0,0,payload.width,payload.height).data,payload.rgba)&&isCurrent()===true;}catch{valid=false;}
  return valid;
 };
 const guarded=(face:PreviewFace)=>{
  if(!current()||previewOriginalMesh(face)!==mesh||classify(face.cornerOffset,face.points)!=="positive")return;
  const offset=face.cornerOffset,source=[mesh.positions[mesh.indices[offset]!]!,mesh.positions[mesh.indices[offset+1]!]!,mesh.positions[mesh.indices[offset+2]!]!] as [Point,Point,Point];
  const fragments=frame.section?clipSectionTriangle(source,frame.section):undefined;
  const fragment=fragments?.filter(row=>row.every((v,i)=>same(project(v.position),face.points[i]!)));
  if(fragments&&fragment?.length!==1)return;
  const uv=fragment?fragment[0]!.map(v=>[0,1].map(axis=>v.barycentric.reduce((sum,w,i)=>sum+w*corners[offset+i]![axis]!,0)) as UV) as [UV,UV,UV]:undefined;
  if(!current()||classify(offset,face.points)!=="positive")return;
  return {...face,texture,uv};
 };
 return {paint(){for(const face of faces){const safe=guarded(face)??{...face,texture:undefined,uv:undefined};for(const _ of paintPreviewFaces(context,[safe],nativeFrame)){} }},count:faces.length};
}
