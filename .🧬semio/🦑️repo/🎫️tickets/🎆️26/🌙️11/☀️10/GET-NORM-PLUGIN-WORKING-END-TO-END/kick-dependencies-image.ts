/** 👟️ Returns the freed blocks of the mounted dependencies image with the repository's own in-place kick. Run from the repository root: `bun <ticket>/kick-dependencies-image.ts`. @see ./kick-dependencies-image.py */
import{execFile}from"node:child_process";
const root=process.cwd(),{createNativeImageKickPortV1,kickNativeImageV1}=await import(root+"/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts");
const run=(program:string,args:readonly string[],signal?:AbortSignal)=>new Promise<string>((done,failed)=>execFile(program,[...args],{signal,maxBuffer:1<<24},(error,out,problem)=>error?failed(Error(`${program} ${args.join(" ")}: ${problem||error.message}`)):done(out)));
const port=createNativeImageKickPortV1(process.platform,{image:root+"/.cache/b/d/fixed.dmg",mountPoint:root+"/.cache/b/d/m",run});
if(port===null)throw Error("no in-place kick on this platform");
console.log(JSON.stringify(await kickNativeImageV1(port,{check:()=>{}})));
