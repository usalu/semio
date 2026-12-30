/** 🔗 Verifies split asset custody and fails on missing, extraneous or symbolic chunks. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtemp,rm,symlink,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {inspectStandaloneIfcPages,verifyStandaloneIfcAssets} from "./ifc-standalone-split-inventory.ts";

const directory=resolve(import.meta.dirname,"🗑️generated");
const base=[".nojekyll","404.html","CNAME","app.js","edition-worker.js","index.html","loader.js","wall.ifc"];
const a="ifc-chunk-A1b2CdEf.js",b="ifc-chunk-87654321.js";
async function withSite(run:(site:string)=>Promise<void>){
  const site=await mkdtemp(join(directory,"split-test-"));
  try{
    await Promise.all(base.map(name=>writeFile(join(site,name),"")));
    await run(site);
  }finally{await rm(site,{recursive:true,force:true})}
}

test("split browser package includes every reachable authenticated chunk",async()=>withSite(async site=>{
  const baseline=await inspectStandaloneIfcPages(site);
  expect(baseline.files.map(row=>row.path)).toEqual(base);
  await writeFile(join(site,"app.js"),'import "./'+a+'";');
  await writeFile(join(site,"edition-worker.js"),'import("./'+b+'");');
  await writeFile(join(site,a),'import "./'+b+'";');
  await writeFile(join(site,b),"export const value=1;");
  const asset=await inspectStandaloneIfcPages(site);
  expect(asset.files.map(row=>row.path)).toEqual([...base,a,b].sort());
  expect(asset.sha256).not.toBe(baseline.sha256);
  await writeFile(join(site,b),"export const value=2;");
  expect((await inspectStandaloneIfcPages(site)).sha256).not.toBe(asset.sha256);
}));

test("split browser package refuses missing, extra or non-owned assets",async()=>withSite(async site=>{
  await writeFile(join(site,"app.js"),'import "./'+a+'";');
  await expect(inspectStandaloneIfcPages(site)).rejects.toThrow("Missing or invalid standalone chunk");
  await writeFile(join(site,a),"");
  await writeFile(join(site,b),"");
  await expect(inspectStandaloneIfcPages(site)).rejects.toThrow("unreachable assets");
  await rm(join(site,b));
  await writeFile(join(site,"arbitrary.js"),"");
  await expect(inspectStandaloneIfcPages(site)).rejects.toThrow();
  await rm(join(site,"arbitrary.js"));
  if(process.platform!=="win32"){
    await rm(join(site,a));
    await symlink(join(site,"app.js"),join(site,a));
    await expect(inspectStandaloneIfcPages(site)).rejects.toThrow(a);
  }
}));

test("browser hosting refuses a stale worker version even with a complete chunk roster",()=>{
  const files=new Map(base.map(name=>[name,Buffer.alloc(0)]));
  files.set("edition-worker.js",Buffer.from('import "./'+a+'";'));
  files.set(a,Buffer.from("export const value=1;"));
  const sha=createHash("sha256");
  for(const name of ["edition-worker.js",a].sort())sha.update(name).update(new Uint8Array([0])).update(files.get(name)!);
  const version=sha.digest("hex").slice(0,16);
  files.set("index.html",Buffer.from('<html data-ifc-worker-version="'+version+'">'));
  expect(()=>verifyStandaloneIfcAssets(files)).not.toThrow();
  files.set(a,Buffer.from("export const value=2;"));
  expect(()=>verifyStandaloneIfcAssets(files)).toThrow("Incorrect HTML worker version");
});
