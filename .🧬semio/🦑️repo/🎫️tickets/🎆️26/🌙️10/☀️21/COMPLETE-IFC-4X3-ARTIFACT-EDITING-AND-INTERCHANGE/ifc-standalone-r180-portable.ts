import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {sectionFile,renderFile,sectionFastSource,renderFastSource} from "./ifc-section-fast-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(sectionFile);
const files=[
  [sectionFile,sectionFastSource,"6ca242fac1dec1a3501cc50f2d5207b02db8ed0f147cbe607f55af6e66d3bf62","b4e8abd83dfb826890a6568abcfcd45815c1c8739e8a6a697d127abae40ddd4e"],
  [renderFile,renderFastSource,"557be932ce1df4064cc1f219450533d77c738585e76d423535aabc537af2a1a5","3b2604052f9523d4fb2e9d41e0c52e92078132145ac48c85af72dd2c69bafaf9"],
] as const;
export const updates=new Map<string,string>();
export const plan=files.map(([file,transform,before,after])=>{
  const source=readFileSync(file,"utf8");
  assert.equal(sha(source),before,file);
  const target=transform(source);
  assert.equal(sha(target),after,file);
  updates.set(file,target);
  return {file:relative(process.cwd(),file).split(sep).join("/"),before,after,bytes:Buffer.byteLength(target)};
});
if(import.meta.main) {
  const body=JSON.stringify({version:1,scope:"ifc-standalone-fast-sections",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,body);
  console.log(sha(body));
}
