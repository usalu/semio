/** 🔄️ Contract: the Cargo sync covers every workspace that owns a `Cargo.lock`: the admitted repository workspaces plus every unadmitted one (bridges, lone packages) a lock decides, exactly the set `repo stage lock` and the land lock check derive from the limits inventory; a workspace without a lock is not fetched. The set equals an independent glob of the lock files, on a synthetic checkout and on this one. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import glob from "fast-glob";
import {discoverCargoWorkspaces} from "../../🟦️.ts";
import {cargoLockOwnerManifestsV1} from "../../../../🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts";
import limits from "../../../../🏗️build/🚧️limits/🔣️.json";
import {cargoSyncManifestsV1} from "../🟦️.ts";

const root=process.cwd();
const root_toml='[workspace]\nresolver="2"\nmembers=["✏️s/a"]\n[workspace.metadata.semio.repository]\nschema-version=1\nowner-manifests=[]\nmember-manifests=["✏️s/a/Cargo.toml"]\nexclude-patterns=[]\n';
const lone=(name:string,workspace:boolean)=>(workspace?"[workspace]\n":"")+'[package]\nname="'+name+'"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="🦀️.rs"\n';

test("a bridge-like workspace with a lock is synchronized, one without a lock is not",()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("SEMIO_TEST_ARTIFACT_DIR is required");mkdirSync(output,{recursive:true});
 const area=mkdtempSync(join(output,"cargo-sync-owners-"));
 try{
  const put=(path:string,body:string)=>{mkdirSync(dirname(join(area,path)),{recursive:true});writeFileSync(join(area,path),body);};
  put("Cargo.toml",root_toml);put("Cargo.lock","version = 4\n");put("✏️s/a/Cargo.toml",lone("a",false));put("✏️s/a/🦀️.rs","");
  put("✏️s/p/🏭️bridge/Cargo.toml",lone("bridge",true));put("✏️s/p/🏭️bridge/🦀️.rs","");put("✏️s/p/🏭️bridge/Cargo.lock","version = 4\n");
  put("✏️s/q/unlocked/Cargo.toml",lone("unlocked",true));put("✏️s/q/unlocked/🦀️.rs","");
  expect(discoverCargoWorkspaces(area).map(owner=>owner.manifest)).toEqual(["Cargo.toml"]);
  const expected=glob.sync("**/Cargo.lock",{cwd:area,onlyFiles:true}).map(path=>join(dirname(path),"Cargo.toml").replace(/^\.\//u,"")).sort();
  expect(expected).toEqual(["Cargo.toml","✏️s/p/🏭️bridge/Cargo.toml"]);
  expect([...cargoSyncManifestsV1(area)]).toEqual(expected);
  expect(cargoLockOwnerManifestsV1(area)).toContain("✏️s/p/🏭️bridge/Cargo.toml");
 }finally{rmSync(area,{recursive:true,force:true});}
});

test("every lock-owning workspace of this checkout is synchronized",()=>{
 const synced=new Set(cargoSyncManifestsV1(root));
 const locks=glob.sync(["Cargo.lock",...limits.roots.map(name=>name+"/**/Cargo.lock")],{cwd:root,onlyFiles:true,followSymbolicLinks:false,ignore:["**/node_modules/**","**/target/**","**/🗑️generated/**","**/🤖️generated/**","**/dist/**","**/build/**"],dot:false});
 const missing=locks.map(path=>join(dirname(path),"Cargo.toml").replace(/^\.\//u,"")).filter(manifest=>!synced.has(manifest));
 expect(missing).toEqual([]);
 expect(locks.length).toBeGreaterThan(100);
 for(const manifest of ["✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.toml","🌎️hub/Cargo.toml"])expect(synced.has(manifest),manifest).toBe(true);
 for(const owner of discoverCargoWorkspaces(root))expect(synced.has(owner.manifest),owner.manifest).toBe(true);
},600000);
