/** 🌱 Posed cutaways of the two coarse gardener bodies, independent of drawing availability. */
import {mkdirSync,readFileSync} from "node:fs"
import {join,resolve} from "node:path"
import sharp from "sharp"
import {renderDepth} from "./depth-raster"
const ticket=resolve(import.meta.dir,"..")
const staffage=resolve(ticket,"../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage")
const mod=(p:string)=>import(join(staffage,"🔨️modules",p,"🟦️.ts"))
const {evaluate}=await mod("🧮️evaluation")
const {poseSoup,surfacesAt}=await mod("🎨️depiction/🧊️axonometric/🧱️mesh")
const {frameDataOf,Slots}=await mod("🧊️volume/🧷️frames")
const {solidLook}=await mod("🧊️volume/🎨️looks")
const {longestArrowMm}=await mod("🎨️depiction/🏗️structural-view")
const {restBounds,boundsDeviation}=await mod("🧊️volume/📦️bounds")
const catalog=join(staffage,"🗂️catalog")
const read=(p:string)=>JSON.parse(readFileSync(join(catalog,p,"🔣️.json"),"utf8"))
const [slug="👤️humans/kneeling-gardener",requestedScales="200,500",clip="dig-cycle",tag="gardener-proof",styleId="retro"]=process.argv.slice(2)
const {asset}=read(slug)
const {rendition}=read(slug+"/🎭️styles/"+styleId)
const {style}=read("🎭️styles/"+styleId)
const out=join(ticket,"🗑️generated",styleId,tag)
mkdirSync(out,{recursive:true})
const cells: {input:Buffer,left:number,top:number}[]=[]
let cell=0
for(const denominator of requestedScales.split(",").map(Number)){
 const clone=structuredClone(asset)
 const solids=rendition.volumes[denominator].body
 const ink=new Map(solids.map((s:any)=>[s.id,style.swatches[s.swatch].light]))
 clone.volumes[denominator].body=solids
 console.log(denominator,boundsDeviation(restBounds(asset,solids,denominator),restBounds(asset,asset.volumes[denominator].body,denominator)))
 for(const query of [{kind:"pose",pose:asset.presentation.defaultPose},{kind:"clip",clip,timeS:.6}]){
  const state=evaluate(clone,query,{kind:"scale",scale:{denominator:100}})
  const slots=new Slots(), mm=denominator/1000
  const frame=frameDataOf({asset:clone,views:["light-solid"],theme:"light",mm,longestMm:longestArrowMm(asset.dimensions.heightM/mm),looks:{thermal:undefined,forces:undefined,moments:undefined,fixed:{"light-solid":solidLook("light","light-solid",surfacesAt(clone,denominator,"body"))}},slots},state,{})
  const soup=poseSoup(clone,frame,slots.map,denominator,"body")
  const polys=[]
  for(let t=0;t<soup.part.length;t++){
   const part=soup.parts[soup.part[t]]
   if(!ink.has(part.id))continue
   const tri=[0,1,2].map(c=>{const i=soup.indices[3*t+c]*3;const [z,y,x]=soup.vertices.slice(i,i+3);return [x*.8+z*.6,y*.93+(x*.6-z*.8)*.36,(z*.8-x*.6)*.93+y*.36]})
   polys.push({tri,colour:ink.get(part.id)})
  }
  if(!polys.length)throw Error("No coloured solids in posed mesh")
  const x=(cell%2)*300, y=Math.floor(cell/2)*270
  const label=Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="290" height="24"><text x="0" y="18">1:'+denominator+' '+(query.pose??query.clip)+'</text></svg>')
  cells.push({input:label,left:x+10,top:y},{input:await renderDepth(polys,278,238),left:x+8,top:y+22})
  cell++
 }
}
await sharp({create:{width:600,height:Math.ceil(cell/2)*270,channels:3,background:"#fff9e9"}}).composite(cells).png().toFile(join(out,tag==="gardener-proof"?"pose.png":slug.split("/").at(-1)+"-volume.png"))
