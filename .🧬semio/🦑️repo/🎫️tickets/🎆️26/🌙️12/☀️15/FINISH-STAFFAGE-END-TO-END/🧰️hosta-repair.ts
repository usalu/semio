import { findingsOfText } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🩺️findings/🧵️worker/🟦️.ts"
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts"
const path=process.argv[2]
const text=await Bun.file(path).text()
const {asset:a}=JSON.parse(text)
const r=a.representations[500],v=a.volumes[500]
r.geometry=structuredClone(a.representations[200].geometry)
for(const view of Object.values(r.geometry)) for(const s of view) delete s.penMm
for(const s of v.body){
 if(s.id.startsWith("petiole")) s.slender=true
 if(s.id.startsWith("blade")) for(const [i,p] of s.vertices.entries()) p[1]=+(p[1]+([0,0.003,0.013,0.021,0.011,0,0][Math.floor(i/8)])).toFixed(8)
}
for(const s of v.structure){
if(s.id.startsWith("m-blade")) s.slender=true
if(s.id.startsWith("m-shoot")) {
 for(const k of ["kind","bone","material","role","tone","axis","origin","profile"])delete s[k]
 s.of=s.member+"-neck"
}
if(s.id==="m-root-plate") s.profile=[[0,0.046],[0.076,0.04]]
if(s.id==="k-root-plate"){s.radii=[0.04,0.038,0.04];s.transform.translation=[0,0.038,0]}
}
const issues=findingsOfText(JSON.stringify({asset:a}))
console.log(issues.length,...issues.map(i=>i.message.en))
console.log(JSON.stringify(measureSuitability(a,r,500,DEFAULT_PRINT_PROFILE)).slice(-550))
if(issues.length===0) await Bun.write(process.argv[3],JSON.stringify({r,v}))
