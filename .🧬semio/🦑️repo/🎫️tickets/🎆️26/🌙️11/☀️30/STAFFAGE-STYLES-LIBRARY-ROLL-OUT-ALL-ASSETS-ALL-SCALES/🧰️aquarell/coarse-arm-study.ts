/** 🖐 Trace each rider's and knitter's arm through native alternate poses at 1:500. */
import {join,resolve} from "node:path"
import {mkdirSync,writeFileSync} from "node:fs"
const S=resolve(import.meta.dir,"../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"), dir=join(import.meta.dir,"../🗑️generated/aquarell/arm-study")
const {DEFAULT_CATALOG_ROOT,loadCatalogFromFiles,loadStyles,readRendition}=await import(join(S,"🔨️modules/🗂️catalog/📥️files/🟦️.ts"))
const {evaluate}=await import(join(S,"🔨️modules/🧮️evaluation/🟦️.ts"))
const {depict,textlessDepictionOptions}=await import(join(S,"🔨️modules/🎨️depiction/🟦️.ts"))
const {writeSvg}=await import(join(S,"🔨️modules/📤️export/🖼️svg/🟦️.ts"))
const tag=process.argv[2],slugs=["cyclist","e-scooter-rider","elderly-person-knitting"],style=(await loadStyles(DEFAULT_CATALOG_ROOT)).map(s=>s.style).find(s=>s.id==="aquarell")
mkdirSync(dir,{recursive:true})
const records=[]
for(const loaded of (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT,undefined,new Set(slugs))).loaded){
 const {asset}=loaded,{rendition}=await readRendition(loaded.categoryFolder,loaded.folder,"aquarell",DEFAULT_CATALOG_ROOT)
 const queries=[...asset.poses.map(p=>[p.id,{kind:"pose",pose:p.id}]),...asset.clips.map(c=>[c.id,{kind:"clip",clip:c.id,timeS:c.durationS*.4}])]
 for(const [id,query] of queries){
  const selector={kind:"scale",scale:{denominator:500}},styled=evaluate(asset,query,selector,{style,rendition}),real=evaluate(asset,query,selector)
  for(const view of ["elevation","front","plan"]){
   const bounds=(state,reference)=>{
    const pts=state.shapes[view].filter(s=>s.shape.id==="arms"||/^(arm|forearm|hand)-[lr]$/.test(s.shape.bone)).flatMap(s=>s.rings.flat())
    return [Math.min(...pts.map(p=>p.x)),Math.min(...pts.map(p=>p.y)),Math.max(...pts.map(p=>p.x)),Math.max(...pts.map(p=>p.y))]
   }
   const a=bounds(styled,false),b=bounds(real,true)
   records.push([asset.id,id,view,Math.max(...a.map((v,i)=>Math.abs(v-b[i])))])
   if(view==="elevation")writeFileSync(join(dir,`${asset.id}-${id}-${tag}.svg`),writeSvg(depict(styled,{...textlessDepictionOptions("aquarell","light-solid",500,view),marginMm:.2})))
  }
 }
}
writeFileSync(join(dir,`${tag}.json`),JSON.stringify(records))
