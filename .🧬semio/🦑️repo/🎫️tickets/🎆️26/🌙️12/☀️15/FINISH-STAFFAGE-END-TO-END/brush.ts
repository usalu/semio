import {evaluate} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts"
const p='🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🐕️animals/red-squirrel/'
for(const style of ['','futuristic','manga']){
const {asset}=await Bun.file(p+'🔣️.json').json()
if(style)asset.representations[500].geometry=(await Bun.file(p+'🎭️styles/'+style+'/🔣️.json').json()).rendition.representations[500].geometry
const s=evaluate(asset,{kind:"pose",pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator:500}}).shapes.plan
const a=s.filter(x=>x.shape.role!=='ground').flatMap(x=>x.rings.flat().map(p=>({...p,id:x.shape.id})))
for(const key of ['x','y']){
a.sort((x,y)=>x[key]-y[key]);console.log(style,key,a[0][key],a[0].id,a.at(-1)[key],a.at(-1).id)
}
}
