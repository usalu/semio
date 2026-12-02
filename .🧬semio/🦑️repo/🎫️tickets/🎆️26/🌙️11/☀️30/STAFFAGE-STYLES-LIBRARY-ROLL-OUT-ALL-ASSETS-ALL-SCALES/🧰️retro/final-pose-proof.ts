/** 🎞️ Review the secondary poses and unlit volumes changed in Retro's final pass. */
import {mkdirSync,writeFileSync} from "node:fs"
import {join,resolve} from "node:path"
const out=resolve(import.meta.dir,"../🗑️generated/retro/retro-final-detail")
mkdirSync(out,{recursive:true})
async function run(input:string,args:string[],label:string) {
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(import.meta.dir,input),...args],{stdout:"pipe",stderr:"pipe"})
  const [stdout,stderr,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited])
  writeFileSync(join(out,label+".log"),stdout+stderr)
  console.log(label,exit)
  if(exit)process.exitCode=1
}
for(const [id,pose,scale] of [
  ["doctor-with-clipboard","writing-note","50,100,200,500"],
  ["dancer","releve-first","50,100,200,500"],
  ["jogger","flight-l","50,100,200,500"],
  ["city-car","bonnet-open","50,100,200"],
  ["city-car","hatch-open","50,100,200"]]){
  await run("proof.ts",["--asset",id,"--scale",scale,"--pose",pose,"--tag","retro-final-detail","--no-png","1"],id+"-"+pose)
}
for(const [asset,scales,clip] of [
  ["👤️humans/doctor-with-clipboard","50,500","read-and-note"],
  ["👤️humans/dancer","50,500","pirouette"],
  ["👤️humans/jogger","50,500","run-cycle"],
  ["🚜️vehicles/city-car","50","park-and-open-hatch"]]){
  await run("gardener-volume-proof.ts",[asset,scales,clip,"retro-final-detail"],asset.split("/")[1]+"-unlit")
}
