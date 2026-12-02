/** 🤾 Coarse hand solids must match their depiction and thermal bindings. */
import {readFileSync,readdirSync} from "node:fs";
import {resolve,join} from "node:path";
import {Box3,Vector3} from "three";
import assert from "node:assert/strict";
const folder=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/volleyball-player");
const read=file=>JSON.parse(readFileSync(file,"utf8"));
const {asset}=read(join(folder,"🔣️.json"));
const parts=(volume,side)=>volume.body.filter(s=>["hand-"+side,"fingers-"+side].includes(s.bone));
for(const side of ["l","r"]){
 const v=asset.volumes["200"],hands=parts(v,side);
 assert.equal(hands.length,1,"1:200 uses one hand loft per wrist");
 const hand=hands[0];
 for(const view of ["elevation","front","plan"])assert.deepEqual(hand.sections,asset.representations["200"].geometry[view].find(p=>p.id===hand.id).sections);
 const bound=new Box3().setFromPoints(hand.sections.flatMap(s=>[-1,1].map(sign=>new Vector3(s.at[0],s.at[1]+sign*s.ry,s.at[2]+sign*s.rx))));
 const size=bound.getSize(new Vector3());assert(Math.min(size.x,size.y,size.z)>=.03);
 assert(v.thermal.some(v=>v.of===hand.id&&v.region==="hand-skin"));
 assert.equal(parts(asset.volumes["50"],side).length,15);
}
for(const id of readdirSync(join(folder,"🎭️styles"))){
 const {rendition:r}=read(join(folder,"🎭️styles",id,"🔣️.json"));
 const v=r.volumes["200"],kinds=side=>parts(v,side).map(p=>p.kind).sort();
 assert.deepEqual(kinds("l"),kinds("r"));assert(kinds("r").length>0);
 for(const view of ["elevation","front","plan"]){const shapes=r.representations["200"].geometry[view],n=side=>shapes.filter(p=>["hand-"+side,"fingers-"+side].includes(p.bone)).length;assert.equal(n("r"),n("l"));assert(n("r")>0);}
 console.log(id,kinds("r"));
}
