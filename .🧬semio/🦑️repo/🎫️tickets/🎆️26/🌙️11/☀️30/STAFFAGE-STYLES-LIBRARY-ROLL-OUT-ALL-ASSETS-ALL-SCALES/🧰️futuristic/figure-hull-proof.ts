/** 🌓 Compare each figure’s native drawing and model-shell offset at its printed scale. */
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const staff = resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const load = (name:string) => import(join(staff,"🔨️modules",name,"🟦️.ts"));
const { evaluate } = await load("🧮️evaluation");
const { modelOf } = await load("🧊️volume");
const { depict,loadAxonometric,textlessDepictionOptions } = await load("🎨️depiction");
const { writeSvg } = await load("📤️export/🖼️svg");
const root=join(staff,"🗂️catalog");
const read=(...bits:string[])=>JSON.parse(readFileSync(join(root,...bits,"🔣️.json"),"utf8"));
const style=read("🎭️styles","futuristic").style;
const slug=process.argv[2]||"barista";
const dest=resolve(import.meta.dirname,"..","🗑️generated","futuristic","figure-audit");
mkdirSync(dest,{recursive:true});
const asset=read("👤️humans",slug).asset, source=read("👤️humans",slug,"🎭️styles","futuristic").rendition;
await loadAxonometric();
for(const [variant,width] of [["registry",0.18],["matching",0.08],["fine",0.04]] as const){
 const rendition=structuredClone(source);
 rendition.volumes["500"].outlineMm=width;
 for(const shapes of Object.values(rendition.representations["500"].geometry) as any[][])for(const shape of shapes) if(shape.penMm){const body=shape.role==="body";shape.penMm=variant==="fine"?(body?0.04:0.03):(body?0.08:0.06);}
 const styling={style,rendition};
 const state=evaluate(asset,{kind:"pose",pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator:500}},styling);
 for(const theme of ["light","dark"]){
  const view=theme+"-solid";
  const model=await modelOf(asset,{poses:[],clips:[],scale:500,view,style:"futuristic",styling});
  const offsets=new Set(model.solids.map((s:any)=>s.shell?.offsetM));
  if(offsets.size!==1||!offsets.has(width*.5)) throw Error(JSON.stringify([...offsets]));
  for(const pov of ["front","plan","elevation","axonometric"]){
   const opt={...textlessDepictionOptions("futuristic",view,500,pov),marginMm:.20};
   const svg=writeSvg(depict(state,opt));
   writeFileSync(join(dest,[slug,variant,theme,pov].join("-")+".svg"),svg);
  }
  console.log(slug,variant,theme,"stage model",model.solids.length,"solids, offset",width*.5,"m");
 }
}