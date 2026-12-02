/** 🖼️ Verify each assigned Aquarell asset in its default pose and one moving pose. */
import {mkdirSync,writeFileSync,readFileSync,existsSync} from "node:fs"
import {join,resolve} from "node:path"
import sharp from "sharp"
const [group,category,slug,clip,scales,volumeOnly]=process.argv.slice(2)
const tag="ra-"+group+"-"+slug
const generated=resolve(import.meta.dir,"../🗑️generated/aquarell")
const out=join(generated,tag)
mkdirSync(out,{recursive:true})
async function run(path:string,args:string[],label:string) {
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",resolve(import.meta.dir,path),...args],{stdout:"pipe",stderr:"pipe"})
  const [stdout,stderr,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited])
  writeFileSync(join(out,label+".log"),stdout+stderr)
  if(exit)process.exitCode=1
  console.log(label,exit)
  return stdout
}
await run("schema.ts",[category+"/"+slug],"schema")
await run("check.ts",[slug],"envelope")
const tiles=[]
for (const denom of scales.split(",")){
  for(const [pose,args] of [["rest",[]],["motion",["--clip",clip,"--t",".6"]]] as const) {
    const text=await run("c-look.ts",["--asset",slug,"--scale",denom,"--tag",tag+"-"+pose,...args],denom+"-"+pose)
    const name=text.trim().split("\n").at(-1)
    if(!name||!existsSync(name)||text.includes("MISMATCH!")||!text.includes("validateRendition: ok"))process.exitCode=1
    else tiles.push(await sharp(name).resize(840,205,{fit:"contain",background:"#faf5e8"}).png().toBuffer())
  }
}
if(volumeOnly){
  await run("../🧰️retro/gardener-volume-proof.ts",[category+"/"+slug,volumeOnly,clip,tag,"aquarell"],"volume")
  tiles.push(await sharp(join(out,slug+"-volume.png")).resize(840,400,{fit:"contain",background:"#faf5e8"}).png().toBuffer())
}
let top=0
const composite=[]
for(const input of tiles){
  composite.push({input,top,left:0});top+=(await sharp(input).metadata()).height!
}
if(top)await sharp({create:{width:840,height:top,channels:3,background:"#faf5e8"}}).composite(composite).jpeg().toFile(join(out,"contact.jpg"))
