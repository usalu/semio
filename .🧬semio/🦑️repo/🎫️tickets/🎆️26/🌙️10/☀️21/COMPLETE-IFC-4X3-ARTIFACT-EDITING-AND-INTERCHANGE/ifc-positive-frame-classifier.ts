/** 🌓 Binds positive textured fragments to the active orthographic frame and section. */
import { ownsPositiveTexture,type PositiveTextureOwner } from "./ifc-positive-preview-proof.ts";
import { positiveTextureSide } from "./ifc-positive-texture-side.ts";
import type { IfcTypePreviewMesh } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import { previewProjection,type Point } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import { clipSectionTriangle,type SectionPlane } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/section.ts";

type View=Parameters<typeof previewProjection>[0]&{section?:SectionPlane};
type Triangle=readonly [Point,Point,Point];
type Side=ReturnType<typeof positiveTextureSide>;
const cameraKeys=["yaw","pitch","zoom","panX","panY"] as const;
const same=(a:Point,b:Point)=>a[0]===b[0]&&a[1]===b[1]&&a[2]===b[2];

/** 🔒 Recomputes one face's exact prepared fragment against the live owned frame. */
export function positiveFrameClassifier(owner:PositiveTextureOwner,mesh:IfcTypePreviewMesh,map:bigint,texture:bigint,frame:View,isCurrent:()=>boolean){
 const width=frame.width,height=frame.height,radius=frame.view.radius,center=[...frame.view.center] as Point;
 const camera={...frame.camera},section=frame.section&&{...frame.section};
 if(![width,height,radius,camera.zoom].every(value=>Number.isFinite(value)&&value>0)||
    !cameraKeys.every(key=>Number.isFinite(camera[key]))||!center.every(Number.isFinite)||
    section&&!Number.isFinite(section.offset))return;
 let live=true;
 const current=()=>{
  if(!live)return false;
  try {
   live=isCurrent()===true&&frame.width===width&&frame.height===height&&frame.view.radius===radius&&same(frame.view.center,center)&&
     cameraKeys.every(key=>camera[key]===frame.camera[key])&&
     section?.axis===frame.section?.axis&&section?.side===frame.section?.side&&
     section?.offset===frame.section?.offset&&ownsPositiveTexture(owner,mesh,map,texture);
  }catch{live=false;}
  return live;
 };
 if(!current())return;
 const {project}=previewProjection({width,height,camera,view:{center,radius}});
 return (offset:number,projected:Triangle):Side=>{
  if(!current()||!Number.isInteger(offset)||offset<0||offset%3!==0||offset+2>=mesh.indices.length)return "indeterminate";
  const source=[mesh.positions[mesh.indices[offset]!]!,mesh.positions[mesh.indices[offset+1]!]!,mesh.positions[mesh.indices[offset+2]!]!] as const;
  try {
   const fragments=section?clipSectionTriangle(source,section).map(row=>[row[0].position,row[1].position,row[2].position] as const):[source];
   const matched=fragments.filter(row=>row.every((point,i)=>same(project(point),projected[i]!)));
   if(matched.length!==1||!current())return "indeterminate";
   return positiveTextureSide({source,fragment:matched[0]!,projected,camera,
    verifiedPositiveWinding:true,verifiedFragment:true,verifiedProjection:true});
  }catch{return "indeterminate";}
 };
}
