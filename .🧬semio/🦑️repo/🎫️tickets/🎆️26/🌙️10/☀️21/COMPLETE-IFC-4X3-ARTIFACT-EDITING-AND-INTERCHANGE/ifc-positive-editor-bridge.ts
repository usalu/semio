/** 🎨 Binds retained positive type texture to the exact current editor frame. */
import {positiveTexturePixels,type PositiveTextureOwner} from "./ifc-positive-preview-proof.ts";
import {positiveFrameClassifier} from "./ifc-positive-frame-classifier.ts";
import type {IfcTypePreviewMesh} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import {previewOriginalMesh,previewProjection,type PreviewFace,type Point,type ViewTexture,type drawPreview} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import {clipSectionTriangle} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/section.ts";
type Frame=Parameters<typeof drawPreview>[1];type UV=[number,number];
const same=(a:ArrayLike<number>,b:ArrayLike<number>)=>a.length===b.length&&Array.from(a).every((v,i)=>v===b[i]);
/** 🔒 Creates a scoped canvas and revalidates source, pixels, projection and clipped UV on each paint. */
export function createPositiveEditorBridge(mesh:IfcTypePreviewMesh,owner:PositiveTextureOwner){
 const payload=positiveTexturePixels(owner,mesh);if(!payload)return;
 const canvas=document.createElement("canvas");canvas.width=payload.width;canvas.height=payload.height;const pixels=canvas.getContext("2d");if(!pixels)return;
 const image=pixels.createImageData(payload.width,payload.height);image.data.set(payload.rgba);pixels.putImageData(image,0,0);
 const corners=payload.corners.map(([u,v])=>[u*payload.width,v*payload.height] as UV),texture:ViewTexture={image:canvas,corners:corners.map(p=>[...p])};
 let valid=true;const current=()=>{if(!valid)return false;try{valid=!!positiveTexturePixels(owner,mesh)&&texture.image===canvas&&canvas.width===payload.width&&canvas.height===payload.height&&texture.corners.length===corners.length&&texture.corners.every((p,i)=>same(p,corners[i]!))&&same(pixels.getImageData(0,0,payload.width,payload.height).data,payload.rgba);}catch{valid=false;}return valid;};
 return {mesh,texture,current,frame(frame:Frame,isCurrent:()=>boolean){
  if(!current())return;const classify=positiveFrameClassifier(owner,mesh,owner.textureMapId,owner.textureId,frame,isCurrent);if(!classify)return;
  const project=previewProjection(frame).project;
  return {mesh,texture,select(face:PreviewFace){
   if(!current()||face.texture!==texture||previewOriginalMesh(face)!==mesh||classify(face.cornerOffset,face.points)!=="positive")return;
   const offset=face.cornerOffset,source=[mesh.positions[mesh.indices[offset]!]!,mesh.positions[mesh.indices[offset+1]!]!,mesh.positions[mesh.indices[offset+2]!]!] as [Point,Point,Point];
   const fragments=frame.section?clipSectionTriangle(source,frame.section):undefined,fragment=fragments?.filter(row=>row.every((v,i)=>same(project(v.position),face.points[i]!)));
   if(fragments&&fragment?.length!==1)return;
   const uv=fragment?fragment[0]!.map(v=>[0,1].map(axis=>v.barycentric.reduce((sum,w,i)=>sum+w*corners[offset+i]![axis]!,0)) as UV) as [UV,UV,UV]:undefined;
   if(!current()||classify(offset,face.points)!=="positive")return;
   return {texture,uv};
  }};
 }};
}
