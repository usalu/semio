/** 🎞️ Render default poses, sample motion and validate one authored Retro chunk within one capacity grant. */
import sharp from "sharp"
import {mkdirSync,writeFileSync,readdirSync} from "node:fs"
import {join,resolve} from "node:path"
const [tag,category,...entries]=process.argv.slice(2)
const here=import.meta.dir
const destination=resolve(here,"../🗑️generated/retro",tag)
mkdirSync(destination,{recursive:true})
let failures=0
async function verify(script:string,args:string[],file?:string) {
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(here,script),...args],{stdout:"pipe",stderr:"inherit"})
  const output=await new Response(child.stdout).text()
  if(file)writeFileSync(join(destination,file),output)
  const status=await child.exited
  if(status!==0){failures++;console.error(output)}
  console.log(file??output.trim())
}
for(const entry of entries){
  const [slug,clip,scales="50,100,200,500",volumeOnly]=entry.split("=")
  const common=["--asset",slug,"--scale",scales]
  await verify("proof.ts",[...common,"--tag",tag],slug+"-pose.log")
  await verify("proof.ts",[...common,"--clip",clip,"--t","0.6","--no-png","1"],slug+"-clip.log")
  if(volumeOnly)await verify("gardener-volume-proof.ts",[category+"/"+slug,volumeOnly,clip,tag],slug+"-volume.log")
}
await verify("retro-b-schema.ts",entries.map(entry=>category+"/"+entry.split("=")[0]),"schema.log")
if(!failures&&entries.length>1){
  const files=readdirSync(destination).filter(name=>name.endsWith(".png")).sort()
  const layers=[]
  for(const [index,name] of files.entries()){
    const input=await sharp(join(destination,name)).resize({width:650,height:850,fit:"inside"}).jpeg().toBuffer()
    layers.push({input,left:index%2*650,top:Math.floor(index/2)*850})
  }
  await sharp({create:{width:1300,height:Math.ceil(files.length/2)*850,channels:3,background:"white"}}).composite(layers).jpeg().toFile(join(destination,"all.jpg"))
}
process.exitCode=failures?1:0
