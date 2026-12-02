/** 🐮 Resolve recumbent soft-tissue travel on a sliding attachment and keep walking udder swing on its hinge. */
import {dir,out,join,readFileSync,writeFileSync,native,solveChain} from "./animal-rig";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const source=join(dir,"dairy-cow","🔣️.json"),raw=readFileSync(source,"utf8"),doc=JSON.parse(raw),a=doc.asset;
const c=JSON.parse(readFileSync(join(out,"dairy-cow-plant.json"),"utf8"));
a.clips[a.clips.findIndex(k=>k.id===c.id)]=c;
for(const a0 of a.anchors.filter(s=>s.id.startsWith("contact-hock-"))){a0.x=-.048;a0.y=-.0802;}
const bone=a.rig.bones.find(b=>b.id==="udder"),id="udder-attachment",index=a.rig.bones.indexOf(bone),angle=39*Math.PI/180;
a.rig.bones.splice(index,0,{id,parent:"pelvis",title:{en:"Compressible udder attachment",de:"Nachgiebige Euteraufhängung"},x:bone.x,y:bone.y,angleDeg:0,lengthM:.1,joint:{type:"prismatic",axisDeg:39,minM:0,maxM:.22}});
bone.parent=id;bone.x=0;bone.y=0;
for(const v of Object.values(a.volumes))v.structure.push({id:"suspensory-ligament",kind:"extrude",bone:id,member:id,part:"member",material:"bone",role:"body",tone:.82,plane:"xy",from:-Math.max(.012,v.denominator*.000076),to:Math.max(.012,v.denominator*.000076),profile:[[-.025,-.012],[.035,.005],[.095,.055],[.083,.076],[.017,.034],[-.034,.006]]});
const travel=d=>({dx:d*Math.cos(angle),dy:d*Math.sin(angle)});
for(const k of [...a.poses,...a.clips.flatMap(c=>c.keys)])if(k.bones?.udder){
 const {dx,dy,...hinge}=k.bones.udder;
 if(dx||dy)k.bones[id]=travel(Math.hypot(dx??0,dy??0)*1.25);
 if(Object.keys(hinge).length)k.bones.udder=hinge;else delete k.bones.udder;
}
const outline=a.representations["50"].geometry.elevation.filter(s=>s.bone==="udder"&&s.kind==="poly").flatMap(s=>s.points);
for(const k of c.keys){
 if(k.t<6)continue;
 const s=native(a,c,k.t).s;s.offsets[id]={dx:0,dy:0};
 const f=solveChain(a.rig,s.offsets,s.root).udder.frame,lowest=Math.min(...outline.map(([x,y])=>f.o[1]+f.u[1]*x+f.v[1]*y));
 k.bones??={};k.bones[id]=travel(Math.max(0,.004-lowest));
}
const e=c.events.find(e=>e.kind==="contact-off"&&e.target==="contact-fn");
e.title={en:"Near fore hoof lifts for kneeling",de:"Nahe Vorderklaue hebt zum Niederknien ab"};
c.events.push({...e,t:2.9,target:"contact-ff",title:{en:"Far fore hoof lifts as the near carpus takes weight",de:"Ferne Vorderklaue hebt beim Belasten der nahen Vorderfußwurzel ab"}});
c.events.sort((l,r)=>l.t-r.t);
const body=a.volumes["50"].body;
for(const view of ["elevation","front"]){
 const shapes=a.representations["50"].geometry[view];
 for(let i=0;i<shapes.length;i++){
  const shape=shapes[i];
  const solidId=view==="front"&&shape.id==="hoof-hf-sil"?"far-hind-claw-inner":view==="elevation"&&shape.id==="far-fore-hoof"?"far-fore-claw-outer":view==="elevation"&&["far-forearm","far-fore-cannon","far-fore-pastern"].includes(shape.id)?shape.id:undefined;
  if(!solidId)continue;
  const {kind,d,points,closed,...attributes}=shape;
  shapes[i]={...attributes,kind:"loft",sections:structuredClone(body.find(s=>s.id===solidId).sections)};
 }
}
const errors=validateAsset(a);if(errors.length)throw Error(JSON.stringify(errors));
if(raw!==readFileSync(source,"utf8"))throw Error("Cow source changed during validation");
writeFileSync(source,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));
