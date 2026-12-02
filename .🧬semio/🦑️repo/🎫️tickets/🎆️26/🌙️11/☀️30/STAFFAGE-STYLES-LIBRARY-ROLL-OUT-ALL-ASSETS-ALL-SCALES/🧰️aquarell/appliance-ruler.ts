/** 📏 Print the reference extent of each component in the drawing board's coordinates. */
import {join,resolve} from "node:path"
const S=resolve(import.meta.dir,"../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage")
const {restBounds}=await import(join(S,"🔨️modules/🧊️volume/📦️bounds/🟦️.ts"))
for(const path of process.argv.slice(2)){
 const a=(await Bun.file(join(S,"🗂️catalog",path,"🔣️.json")).json()).asset
 console.log(path)
 for(const s of a.volumes[50].body){
  const b=restBounds(a,[s],50)
  console.log(s.id,s.bone,s.material,[2,1,0].map(k=>[+b.min[k].toFixed(3),+b.max[k].toFixed(3)].join(":")).join(" "))
 }
}
