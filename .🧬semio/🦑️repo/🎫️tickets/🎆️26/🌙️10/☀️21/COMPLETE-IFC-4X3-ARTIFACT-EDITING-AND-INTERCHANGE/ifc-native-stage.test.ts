import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir,mkdtemp,readFile,rm,writeFile } from "node:fs/promises";
import { writeFileSync } from "node:fs";
import { dirname,join } from "node:path";
import { stageNativeIfcPagesV1 } from "./ifc-native-stage.ts";
import fixture from "./ifc-native-stage-cases.json";

const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
async function writeTree(root:string,files:Readonly<Record<string,string>>){
 for(const [name,body] of Object.entries(files)){
  const path=join(root,name);
  await mkdir(dirname(path),{recursive:true});
  await writeFile(path,body);
 }
}
async function pin(root:string,marker:string,files:Readonly<Record<string,string>>,build?:string){
 const receipt=JSON.stringify({version:1,...(build&&{build}),files:Object.entries(files).map(([path,body])=>({path,bytes:Buffer.byteLength(body),sha256:digest(body)}))});
 await writeFile(join(root,marker),receipt);
 return digest(receipt);
}

test("the native handoff rolls back a failed installed verification and is safe to repeat",async()=>{
 const generated=join(import.meta.dirname,"🗑️generated");
 await mkdir(generated,{recursive:true});
 const scratch=await mkdtemp(join(generated,"native-stage-")),candidate=join(scratch,"site"),checkout=join(scratch,"checkout");
 try{
  await writeTree(candidate,fixture.native);
  await writeTree(checkout,{...fixture.prototype,...fixture.unowned});
  const incomplete={...fixture.native};
  delete (incomplete as Partial<typeof incomplete>)[".nojekyll"];
  const incompleteDigest=await pin(candidate,".semio-site.json",incomplete);
  const prototypeDigest=await pin(checkout,".ifc-poc.json",fixture.prototype,"ifc-proof-of-concept");
  await expect(stageNativeIfcPagesV1({candidate,checkout,nativeDigest:incompleteDigest,prototypeDigest})).rejects.toThrow("unlisted Pages marker .nojekyll");
  expect(await Bun.file(join(checkout,".ifc-poc.json")).exists()).toBe(true);
  const nativeDigest=await pin(candidate,".semio-site.json",fixture.native);
  const input={candidate,checkout,nativeDigest,prototypeDigest};
  const unlisted=join(candidate,"unlisted.txt");
  await writeFile(unlisted,fixture.damaged);
  await expect(stageNativeIfcPagesV1(input)).rejects.toThrow("files outside the native inventory");
  await rm(unlisted);

  const exposed:string[]=[];
  await expect(stageNativeIfcPagesV1(input,{progress:(_done,_total,path)=>{
   exposed.push(path);
   if(path==="index.html")writeFileSync(join(checkout,"r/native/app.js"),fixture.damaged);
  }})).rejects.toThrow("r/native/app.js");
  expect(exposed.at(-1)).toBe("index.html");
  expect(await readFile(join(checkout,"index.html"),"utf8")).toBe(fixture.prototype["index.html"]);
  expect(await readFile(join(checkout,"prototype.js"),"utf8")).toBe(fixture.prototype["prototype.js"]);
  expect(await Bun.file(join(checkout,".ifc-poc.json")).exists()).toBe(true);
  expect(await Bun.file(join(checkout,".semio-site.json")).exists()).toBe(false);
  expect(await Bun.file(join(checkout,"r/native/app.js")).exists()).toBe(false);

  const cancel=new AbortController();
  await expect(stageNativeIfcPagesV1(input,{signal:cancel.signal,progress:()=>cancel.abort()})).rejects.toThrow();
  expect(await readFile(join(checkout,"index.html"),"utf8")).toBe(fixture.prototype["index.html"]);
  expect(await Bun.file(join(checkout,".semio-site.json")).exists()).toBe(false);

  expect((await stageNativeIfcPagesV1(input)).alreadyInstalled).toBe(false);
  expect((await stageNativeIfcPagesV1(input)).alreadyInstalled).toBe(true);
  for(const [name,body] of Object.entries({...fixture.native,...fixture.unowned,CNAME:fixture.prototype.CNAME}))
   expect(await readFile(join(checkout,name),"utf8"),name).toBe(body);
  await writeFile(join(checkout,"r/native/app.js"),fixture.damaged);
  await expect(stageNativeIfcPagesV1(input)).rejects.toThrow("r/native/app.js");
 }finally{await rm(scratch,{recursive:true,force:true});}
});
