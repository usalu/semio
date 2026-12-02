/** 🚗 Render the native front hatch pose at the four catalog scales. */
import {join,resolve} from "node:path"
import {mkdirSync,writeFileSync} from "node:fs"
const S=resolve(import.meta.dir,"../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage")
const {DEFAULT_CATALOG_ROOT,loadCatalogFromFiles,loadStyles,readRendition}=await import(join(S,"🔨️modules/🗂️catalog/📥️files/🟦️.ts"))
const {evaluate}=await import(join(S,"🔨️modules/🧮️evaluation/🟦️.ts"))
const {depict,textlessDepictionOptions}=await import(join(S,"🔨️modules/🎨️depiction/🟦️.ts"))
const {writeSvg}=await import(join(S,"🔨️modules/📤️export/🖼️svg/🟦️.ts"))
const loaded=(await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT,undefined,new Set(["city-car"]))).loaded[0]
const style=(await loadStyles(DEFAULT_CATALOG_ROOT)).map(s=>s.style).find(s=>s.id==="aquarell")
const {rendition}=await readRendition(loaded.categoryFolder,loaded.folder,"aquarell",DEFAULT_CATALOG_ROOT)
const directory=join(import.meta.dir,"../🗑️generated/aquarell")
mkdirSync(directory,{recursive:true})
const query=process.argv[3]==="drive-by" ? {kind:"clip",clip:"drive-by",timeS:.32} : {kind:"pose",pose:process.argv[3]??"hatch-open"}
for(const denominator of [50,100,200,500]){
 const state=evaluate(loaded.asset,query,{kind:"scale",scale:{denominator}},{style,rendition})
 const svg=writeSvg(depict(state,{...textlessDepictionOptions("aquarell","light-solid",denominator,"front"),marginMm:2}))
 writeFileSync(join(directory,`hatch-${process.argv[2]}-${denominator}.svg`),svg)
}
