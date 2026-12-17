import {readFileSync} from "node:fs"
import {measureAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts"
const read = (path:string)=> JSON.parse(readFileSync(path+"/🔣️.json","utf8"))
for(const path of process.argv.slice(2)){
 const {asset}=read(path)
 for(const style of ["realistic","aquarell","manga","goofy","retro","futuristic"]){
 const a=structuredClone(asset)
 if(style!=="realistic"){
 const {rendition:r}=read(path+"/🎭️styles/"+style)
 a.volumes[500].body=r.volumes[500].body
 a.representations[500].geometry=Object.fromEntries(Object.entries(r.representations[500].geometry).map(([v,list])=>[v,list.filter(s=>s.role!=="ground")]))
 }
 const m=measureAsset(a,500,a.presentation.defaultPose)
 console.log(a.id,style,...["elevation","front","plan"].map(v=>m.views[v].iou.toFixed(5)))
 }
}
