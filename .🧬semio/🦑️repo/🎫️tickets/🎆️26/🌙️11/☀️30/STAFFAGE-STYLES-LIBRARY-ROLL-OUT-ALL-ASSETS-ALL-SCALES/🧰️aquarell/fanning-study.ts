/** 🖐 Compare the two hand washes at the four key times and the standing poses. */
import {join,resolve} from "node:path"
import {readFileSync,writeFileSync} from "node:fs"
const S=resolve(import.meta.dir,"../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"), dir=join(import.meta.dir,"../🗑️generated/aquarell")
const {DEFAULT_CATALOG_ROOT,loadCatalogFromFiles,loadStyles,readRendition}=await import(join(S,"🔨️modules/🗂️catalog/📥️files/🟦️.ts"))
const {evaluate}=await import(join(S,"🔨️modules/🧮️evaluation/🟦️.ts"))
const {depict,textlessDepictionOptions}=await import(join(S,"🔨️modules/🎨️depiction/🟦️.ts"))
const {writeSvg}=await import(join(S,"🔨️modules/📤️export/🖼️svg/🟦️.ts"))
const loaded=(await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT,undefined,new Set(["standing-adult"]))).loaded[0]
const style=(await loadStyles(DEFAULT_CATALOG_ROOT)).map(s=>s.style).find(s=>s.id==="aquarell")
const {rendition}=await readRendition(loaded.categoryFolder,loaded.folder,"aquarell",DEFAULT_CATALOG_ROOT)
const original=structuredClone(rendition),candidate=structuredClone(rendition),stage=JSON.parse(readFileSync(join(dir,"fanning-stage.json"),"utf8"))
const baseline=JSON.parse(readFileSync(join(dir,"fanning-original.json"),"utf8"))
original.representations["500"].geometry=baseline.geometry
original.volumes["500"].body=baseline.body
Object.assign(candidate.representations["500"],{geometry:stage.geometry})
Object.assign(candidate.volumes["500"],{body:stage.body})
const selector={kind:"scale",scale:{denominator:500}}
const cases=[...["relaxed","pointing","arms-crossed","hands-warming"].map(p=>[p,{kind:"pose",pose:p}]),...[0,.25,.5,.75,1,1.25,1.5,1.75,2].map(t=>[String(t),{kind:"clip",clip:"fanning",timeS:t}])]
function bounds(state,view){
 const pts=state.shapes[view].filter(s=>s.shape.role!=="ground").flatMap(s=>s.rings.flat())
 return [Math.min(...pts.map(p=>p.x)),Math.min(...pts.map(p=>p.y)),Math.max(...pts.map(p=>p.x)),Math.max(...pts.map(p=>p.y))]
}
const records=[]
for(const [id,query] of cases){
 const reference=evaluate(loaded.asset,query,selector)
 for(const [tag,r] of [["before",original],["after",candidate]]){
  const state=evaluate(loaded.asset,query,selector,{style,rendition:r})
  for(const view of ["elevation","front","plan"]){
   const b=bounds(reference,view)
   const errors=bounds(state,view).map((v,i)=>100*(v-b[i])/(b[2+(i%2)]-b[i%2]))
   records.push({id,tag,view,errors:errors.map(v=>+v.toFixed(2))})
   if(["relaxed","0","0.5","1","1.5"].includes(id)&&view!=="plan"){
    writeFileSync(join(dir,`fanning-${id}-${tag}-${view}.svg`),writeSvg(depict(state,{...textlessDepictionOptions("aquarell","light-solid",500,view),marginMm:.2})))
   }
  }
 }
}
writeFileSync(join(dir,"fanning-study.json"),JSON.stringify(records))
