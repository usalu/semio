/** 🦴 Read one asset's rig for the drawing desk without evaluating its geometry. */
import {mkdirSync,readFileSync,writeFileSync} from "node:fs"
import {basename,dirname,join,resolve} from "node:path"
const ticket=resolve(import.meta.dir,"..")
const staffage=resolve(ticket,"../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage")
const {restFrames}=await import(join(staffage,"🔨️modules/🦴️rig/🟦️.ts"))
const [assetPath,destination]=process.argv.slice(2)
const {asset}=JSON.parse(readFileSync(join(staffage,"🗂️catalog",assetPath,"🔣️.json"),"utf8"))
const frames=restFrames(asset.rig)
const rest=Object.fromEntries(asset.rig.bones.map((bone:any)=>[bone.id,{...frames[bone.id].frame,length:bone.lengthM,parent:bone.parent}]))
const output=join(ticket,"🗑️generated/retro",destination,"study-"+basename(assetPath)+".json")
mkdirSync(dirname(output),{recursive:true})
writeFileSync(output,JSON.stringify({rest,materials:asset.materials.map((m:any)=>m.id)}))
