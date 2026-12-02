/** 🛞 Fit the Manga tyre envelopes and concentric Goofy scooter wheels to their rolling axles. */
import {join,readFileSync,writeFileSync} from "./animal-rig";import {humans} from "./static-work-support";
for(const [slug,style,r] of [["child-on-kick-scooter","goofy",.0725],["child-on-kick-scooter","manga",.0725],["cyclist","manga",.34]] as const){
 const file=join(humans,slug,"🎭️styles",style,"🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),b=doc.rendition;
 for(const [scale,volume] of Object.entries(b.volumes))for(const tyre of volume.body.filter(s=>/^(tyre-(rear|front)|(rear|front)-tyre)$/.test(s.id))){
  const drawings=Object.values(b.representations[scale].geometry).flat().filter(s=>s.id===tyre.id);
  if(style==="goofy"){const f=r/tyre.radii[0],y=tyre.transform.translation[1];tyre.radii[0]=r;tyre.radii[1]=r;tyre.transform.translation[1]=0;for(const s of drawings)for(const ring of s.sections){ring.at[1]=(ring.at[1]-y)*f;ring.rx*=f;}}
  else for(const s of [tyre,...drawings])for(const ring of s.sections){ring.rx=r;ring.ry=r;}
 }
 if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+slug);writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
}