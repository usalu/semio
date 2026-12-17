import {readFileSync,existsSync} from "node:fs";
import {measureAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
const read = path=>JSON.parse(readFileSync(path,"utf8"));
import {worldSolids,extentOf} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts"
import {evaluate} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts"
for(const path of process.argv.slice(2)){
const {asset:a}=read(path+'/🔣️.json')
for(const style of a.id==="tealight"?['futuristic']:['goofy','aquarell','manga','futuristic','retro']){
const {rendition:r}=read(path+'/🎭️styles/'+style+'/🔣️.json')
if(process.env.TRIAL){
const omit={
'used-violin':/^(string1|violin-string-1|string-1$|string-2$)/,
'used-washbasin-vanity':/^(waste$|slat-3$|deck-3$|top-plank-3$|reflected-light-|china-deck-1[0-3]$|bowl-quadrant-1[0-3]$)/,
'used-wc-pan-cistern':/^(outlet-cap$|board-2$|deck-board-3$|hinge-|seat-ring-1[0-3]$|bowl-wall-1[0-3]$)/
}[a.id]
for(const [v,shapes] of Object.entries(r.representations[200].geometry)){
 const ground=r.representations[500].geometry[v].filter(s=>s.role==='ground')
 r.representations[500].geometry[v]=shapes.filter(s=>s.role!=='ground'&&(!omit.test(s.id)||r.volumes[500].body.some(b=>b.id===s.id))).concat(ground)
}
}
a.volumes[500].body=r.volumes[500].body
a.representations[500].geometry=Object.fromEntries(Object.entries(r.representations[500].geometry).map(([v,shapes])=>[v,shapes.filter(s=>s.role!=="ground")]))
const {views}=measureAsset(a,500)
console.log(a.id,style,...["elevation","front","plan"].map(v=>views[v].iou.toFixed(5)))
if(!process.env.LOOK)continue
const state=evaluate(a,{kind:'pose',pose:a.presentation.defaultPose},{kind:'scale',scale:{denominator:500}})
const m=x=>Math.round(x*1000)
const solids=worldSolids(a,state.bones,500)
for(const bone of ['case','lid','strap','violin','bow']){
 const ss=solids.filter(s=>s.bone===bone)
 if(!ss.length)continue
 const e=extentOf(ss)
 console.log(bone,e.min.map(m),e.max.map(m))
}
for(const v of ['front','plan'])for(const x of state.shapes[v]){
 const ps=x.rings.flat()
 console.log(v,x.shape.id,...['x','y'].map(k=>[m(Math.min(...ps.map(p=>p[k]))),m(Math.max(...ps.map(p=>p[k])))]))
}
}
}
