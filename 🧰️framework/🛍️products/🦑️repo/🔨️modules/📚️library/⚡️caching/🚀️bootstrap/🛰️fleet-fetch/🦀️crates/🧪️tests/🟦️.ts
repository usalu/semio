import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import publication from "./publication.json" with {type:"json"};
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetFetchContextV1} from "../../🟦️.ts";
import {cargoLockRegistryCratesV1,cargoRegistryCacheDirectoryV1,fleetCargoRegistryAroundV1,fleetCratesPublishV1,fleetCratesRestoreV1} from "../🟦️.ts";

const scratch:string[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),`fleet-crates-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const run=async(argv:string[],cwd:string,env:Record<string,string>={})=>{const child=Bun.spawn(argv,{cwd,stdout:"pipe",stderr:"pipe",env:{...process.env,...env}}),[out,err,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);return {out,err,code};};

test("the lock reader agrees with Bun's own TOML parser on the repository lockfile",()=>{
 const text=readFileSync(join(import.meta.dir,"../../../../../../../../../Cargo.lock"),"utf8"),ours=cargoLockRegistryCratesV1(text);
 const parsed=Bun.TOML.parse(text) as {package:{name:string;version:string;source?:string;checksum?:string}[]};
 const theirs=parsed.package.filter(row=>row.source==="registry+https://github.com/rust-lang/crates.io-index"&&row.checksum).map(row=>({name:row.name,version:row.version,sha256:row.checksum!}));
 expect(ours.length).toBeGreaterThan(100);expect(ours).toEqual(theirs);
});

test("the cache directory is the one Cargo made, else the sparse crates.io name",async()=>{
 const home=directory("home");expect(await cargoRegistryCacheDirectoryV1(home)).toBe(join(home,"registry","cache","index.crates.io-1949cf8c6b5b557f"));
 mkdirSync(join(home,"registry","cache","index.crates.io-0123456789abcdef"),{recursive:true});expect(await cargoRegistryCacheDirectoryV1(home)).toBe(join(home,"registry","cache","index.crates.io-0123456789abcdef"));
});

test("a second Cargo home takes the locked crate files from the fleet; the real cargo downloads none of them",async()=>{
 const probe=await fetch("https://index.crates.io/config.json",{signal:AbortSignal.timeout(8000)}).then(response=>response.status,()=>0);
 if(probe!==200)return;
 const project=directory("project"),store=directory("store");mkdirSync(join(project,"src"));
 writeFileSync(join(project,"Cargo.toml"),'[package]\nname="probe"\nversion="0.1.0"\nedition="2021"\n[workspace]\n[dependencies]\nitoa="=1.0.11"\nryu="=1.0.18"\n');writeFileSync(join(project,"src","main.rs"),"fn main(){}\n");
 const one=directory("home-one"),two=directory("home-two");
 const context=fleetFetchContextV1({},project,{storeRoot:store});
 const first=await run(["cargo","fetch","-v"],project,{CARGO_HOME:one});expect(first.code,first.err).toBe(0);expect(first.err+first.out).toContain("Downloaded");
 const pins=cargoLockRegistryCratesV1(readFileSync(join(project,"Cargo.lock"),"utf8"));expect(pins.map(pin=>pin.name).sort()).toEqual(["itoa","ryu"]);
 expect(await fleetCratesPublishV1(context,one,pins)).toBe(2);expect(await fleetCratesPublishV1(context,one,pins)).toBe(0);
 const restored=await fleetCratesRestoreV1(context,two,pins);expect(restored).toEqual({placed:2,present:0,missing:0});
 const second=await run(["cargo","fetch","--locked","-v"],project,{CARGO_HOME:two});expect(second.code,second.err).toBe(0);
 expect(second.err+second.out).not.toContain("Downloaded");
 const files=readdirSync(await cargoRegistryCacheDirectoryV1(two)).sort();expect(files).toEqual(["itoa-1.0.11.crate","ryu-1.0.18.crate"]);
},120000);

test("the wrapper restores before and publishes after the fetch it runs, and swallows a fleet that fails",async()=>{
 const project=directory("project"),store=directory("store"),home=directory("home");
 writeFileSync(join(project,"Cargo.toml"),'[package]\nname="p"\nversion="0.1.0"\n');
 const sha="a".repeat(64);writeFileSync(join(project,"Cargo.lock"),`version = 4\n\n[[package]]\nname = "x"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "${sha}"\n`);
 const context=fleetFetchContextV1({},project,{storeRoot:store});let ran=0;
 expect(await fleetCargoRegistryAroundV1(context,{home,manifest:join(project,"Cargo.toml"),workspace:project},async()=>{ran++;return "done";})).toBe("done");expect(ran).toBe(1);
 const broken=fleetFetchContextV1({},project,{storeRoot:"/nonexistent/store"});
 expect(await fleetCargoRegistryAroundV1(broken,{home,manifest:join(project,"Cargo.toml"),workspace:project},async()=>"ok")).toBe("ok");
});

test("registry publication only sends the archives fetched by this Cargo invocation",async()=>{
 const project=directory("publication-project"),home=directory("publication-home");
 const cache=await cargoRegistryCacheDirectoryV1(home),manifest=join(project,"Cargo.toml"),uploads:string[]=[];
 mkdirSync(cache,{recursive:true});writeFileSync(manifest,'[package]\nname="probe"\nversion="1.0.0"\n');
 const rows=publication.archives.map(row=>({...row,checksum:createHash("sha256").update(row.key).digest("hex")}));
 const locked=rows.map(({key,checksum})=>`[[package]]\nname = "${key}"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "${checksum}"\n`).join("\n");
 writeFileSync(join(project,"Cargo.lock"),"version = 4\n\n"+locked);
 const cacheFile=(key:string)=>join(cache,key+"-1.0.0.crate");
 for(const row of rows)if(row.start==="local")writeFileSync(cacheFile(row.key),row.key);
 const fetcher=Object.assign(async(url:Parameters<typeof fetch>[0],options?:Parameters<typeof fetch>[1])=>{
  const digest=String(url).split("/").at(-1),row=rows.find(item=>item.checksum===digest);
  if(options?.method==="PUT"){
   const bytes=await new Response(options.body).text();uploads.push(bytes);return new Response(null,{status:200});
  }
  return row?.start==="fleet"?new Response(row.key,{headers:{"content-length":String(row.key.length)}}):new Response(null,{status:404});
 },{preconnect:()=>{}});
 const context=fleetFetchContextV1({},project,{remote:{endpoint:"http://unused",instance:"test",token:undefined,authenticated:true},fetch:fetcher});
 const request={home,manifest,workspace:project};
 let acquired=0;
 expect(await fleetCargoRegistryAroundV1(context,request,async()=>{
  acquired++;
  for(const row of rows){
   if(row.start==="cargo")writeFileSync(cacheFile(row.key),row.key);
   else expect(readFileSync(cacheFile(row.key),"utf8")).toBe(row.key);
  }
  return "ready";
 })).toBe("ready");
 expect(acquired).toBe(1);
 expect(uploads.sort()).toEqual(publication.uploads);
 expect(await fleetCargoRegistryAroundV1(context,request,async()=>"warm")).toBe("warm");
 expect(uploads.sort()).toEqual(publication.uploads);
});
