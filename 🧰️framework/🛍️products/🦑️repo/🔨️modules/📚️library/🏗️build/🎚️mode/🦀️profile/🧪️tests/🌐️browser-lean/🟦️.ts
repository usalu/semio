import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {wasmCompilerSelectionArgumentsV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {planCargoProfilePolicyV1,renderCargoProfileConfigurationV1,selectedBrowserCargoManifestV1} from "../../🟦️.ts";

test("only captured single Flow and Puzzle browser manifests select no-LTO",()=>{
 const db=new Database(":memory:");db.run("create table approved (path text primary key)");for(const path of fixture.manifests)db.run("insert into approved values (?)",[path]);
 const root=resolve("/workspace"),base={version:1,mode:"release",target:"wasm32-unknown-unknown",producer:"browser-module",operation:"build"},owner={owner:"Cargo.toml",kind:"repository"};
 for(const path of [...fixture.manifests,"other/Cargo.toml"]){
  const manifest=resolve(root,path),args=["build","--locked","--lib","--manifest-path",manifest,"--profile","release","--target","wasm32-unknown-unknown"];
  const selected=selectedBrowserCargoManifestV1(args,manifest,root,root,[path]);expect(selected).toBe(path);
  expect(planCargoProfilePolicyV1({...base,selectedManifest:selected},owner).target.lto).toBe(db.query("select 1 from approved where path = ?").get(path)?"off":"thin");
  for(const extra of [["--workspace"],["--all"],["-p","other"],["--exclude=other"],["--manifest-path",manifest]])expect(selectedBrowserCargoManifestV1([...args,...extra],manifest,root,root,[path])).toBeUndefined();
  expect(selectedBrowserCargoManifestV1(args,manifest,root,root,[])).toBeUndefined();
  expect(selectedBrowserCargoManifestV1(args,resolve(root,"different/Cargo.toml"),root,root,[path])).toBeUndefined();
 }
 expect(planCargoProfilePolicyV1({...base,producer:"browser-canvas",selectedManifest:fixture.manifests[0]},owner).target.lto).toBe("thin");
 expect(planCargoProfilePolicyV1({...base,compositions:["other"],selectedManifest:fixture.manifests[0]},owner).target.lto).toBe("thin");
 db.close();
});


test("only the three captured Play canvas components select the lean canvas release",()=>{
 const db=new Database(":memory:");db.run("create table approved (path text primary key)");for(const path of fixture.canvasManifests)db.run("insert into approved values (?)",[path]);
 try{
  const root=resolve("/workspace"),base={version:1,mode:"release",target:"wasm32-unknown-unknown",producer:"browser-canvas",operation:"build"},owner={owner:"Cargo.toml",kind:"repository"};
  for(const path of [...fixture.canvasManifests,...fixture.manifests,"other/Cargo.toml"]){
   const manifest=resolve(root,path),args=wasmCompilerSelectionArgumentsV1({mode:"release",manifest,configuration:resolve(root,".cargo/config.toml"),selectors:[],threads:false,features:[],noDefaultFeatures:false}).cargo,selected=selectedBrowserCargoManifestV1(args,manifest,root,root,[path]);
   const expected=db.query("select 1 from approved where path = ?").get(path)?"off":"thin";expect(planCargoProfilePolicyV1({...base,selectedManifest:selected},owner).target.lto,path).toBe(expected);
   expect(planCargoProfilePolicyV1({...base,producer:"browser-module",selectedManifest:selected},owner).target.lto,path).toBe(fixture.manifests.includes(path)?"off":"thin");
   for(const extra of [["--workspace"],["-p","other"],["--manifest-path",manifest]])expect(selectedBrowserCargoManifestV1([...args,...extra],manifest,root,root,[path])).toBeUndefined();
  }
  for(const [index,path] of fixture.canvasManifests.entries()){
   const actualOwner=fixture.canvasOwners[index]!,plan=renderCargoProfileConfigurationV1({...base,selectedManifest:path},actualOwner,"repository");expect(plan.plan.role).toBe("browser");expect(plan.plan.target.lto).toBe("off");expect(plan.selectors).toContain("profile.release.lto=\"off\"");
  }
  expect(planCargoProfilePolicyV1({...base,selectedManifest:fixture.canvasManifests[0]}, {...owner,kind:"isolated"}).target.lto).toBe("thin");
  expect(planCargoProfilePolicyV1({...base,selectedManifest:fixture.canvasManifests[0],operation:"check"},owner).target.lto).toBe("thin");
  expect(planCargoProfilePolicyV1({...base,selectedManifest:fixture.canvasManifests[0],compositions:["other"]},owner).target.lto).toBe("thin");
 }finally{db.close();}
});
