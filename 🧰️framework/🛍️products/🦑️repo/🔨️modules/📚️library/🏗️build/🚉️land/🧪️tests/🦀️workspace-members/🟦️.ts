/** 🦀️ Contract: the overlay of a folder outside the cloned roots holds the `Cargo.toml` of every member its Cargo workspace names, literal or glob, even when the member's owner manifest is another file; sources stay out.
 * @see ../../🪟️overlay/🟦️.ts `landManifestFoldersV1` */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {readLandPolicyV1} from "../../🟦️.ts";
import {landCargoMembersV1,landManifestFoldersV1} from "../../🪟️overlay/🟦️.ts";

const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const pkg=(name:string)=>`[package]\nname="${name}"\nversion="0.1.0"\n`;
const tree=(root:string)=>{
 put(root,"ws/Cargo.toml",'[workspace]\nmembers=["a/pkg","b/*/pkg","gone/pkg"]\n');
 put(root,"ws/a/pkg/Cargo.toml",pkg("a"));put(root,"ws/a/pkg/📋️project.json","{}");put(root,"ws/a/pkg/🦀️.rs","x");put(root,"ws/a/pkg/📜️script.ts","x");
 put(root,"ws/b/one/pkg/Cargo.toml",pkg("one"));put(root,"ws/b/two/pkg/Cargo.toml",pkg("two"));put(root,"ws/b/two/other/Cargo.toml",pkg("other"));
 put(root,"ws/target/x/pkg/Cargo.toml",pkg("t"));
};

test("the members of a workspace are found as the independent Python oracle finds them",()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-members-"));
 try{
  tree(directory);
  const result=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(directory,"ws")],{encoding:"utf8"});
  expect(result.status,result.stderr).toBe(0);
  expect(landCargoMembersV1(join(directory,"ws"))).toEqual(JSON.parse(result.stdout));
  expect(JSON.parse(result.stdout)).toEqual(["a/pkg","b/one/pkg","b/two/pkg"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a folder outside the cloned roots gets the Cargo.toml of its workspace members and nothing else of them",()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-members-"));
 try{
  const live=join(directory,"live"),overlay=join(directory,"overlay");
  tree(live);mkdirSync(overlay,{recursive:true});
  landManifestFoldersV1(live,overlay,readLandPolicyV1());
  for(const member of ["a/pkg","b/one/pkg","b/two/pkg"])expect(existsSync(join(overlay,"ws",member,"Cargo.toml")),member).toBe(true);
  for(const path of ["a/pkg/🦀️.rs","a/pkg/📜️script.ts","a/pkg/📋️project.json","b/two/other","gone","target"])expect(existsSync(join(overlay,"ws",path)),path).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
