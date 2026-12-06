import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixture from "./selected-root.json" with {type:"json"};

import treeProfile from "./tree-profile.json" with {type:"json"};

const delivered=join(dirname(import.meta.path),"native-repo-probe.exe"),program=process.env.SEMIO_PUBLIC_TEST_REPO??(existsSync(delivered)?delivered:Bun.which("repo")),root=process.env.SEMIO_WORKSPACE_ROOT??process.cwd();
const schema={type:"object",properties:{version:{const:1},technology:{type:"string"},bundles:{type:"array",minItems:2,items:{type:"string"}},expectedIds:{type:"array",minItems:2,items:{type:"string"}}},required:["version","technology","bundles","expectedIds"],additionalProperties:false};

test("selected tree and export identities do not depend on the caller working directory",()=>{
 if(!program)throw Error("Repo launcher not found");expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const dir=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"tree-root-")),selected=join(dir,"selected"),technology=join(selected,fixture.technology);
 try{
  mkdirSync(join(selected,".🧬semio/🦑️repo"),{recursive:true});writeFileSync(join(selected,"package.json"),JSON.stringify({workspaces:[]}));writeFileSync(join(selected,"📋️project.json"),"{}");mkdirSync(technology);writeFileSync(join(technology,"README.md"),`---\nname: ${fixture.technology}\nkind: user\n---\n`);
  for(const name of fixture.bundles){const folder=join(technology,name);mkdirSync(folder);writeFileSync(join(folder,"unit.txt"),name+"\n");}
  const run=(cwd:string,args:string[])=>{const p=Bun.spawnSync([program!,"--repo",selected,"--json",...args],{cwd,env:{...process.env,SEMIO_LANGUAGE:"en"},stdin:"ignore",stdout:"pipe",stderr:"pipe",timeout:30000});expect(p.exitCode,p.stderr.toString()).toBe(0);return p.stdout.toString();};
  const treeOutside=run(root,["tree","monorepo"]),treeInside=run(selected,["tree","monorepo"]);expect(treeOutside).toBe(treeInside);
  const nodes=JSON.parse(treeOutside),ids:string[]=[];function visit(node:{Kind:string;ID:string;Children?:unknown[]|null}){if(node.Kind==="bundle")ids.push(node.ID);for(const child of node.Children??[])visit(child as typeof node);}visit(nodes);expect(ids.sort()).toEqual([...fixture.expectedIds].sort());expect(new Ajv({strict:false}).validate({const:[...fixture.expectedIds].sort()},ids)).toBe(true);
  const selectedBundles=JSON.parse(run(root,["tree","monorepo","--only-bundle"]));
  const projectedIds:string[]=[];
  function collectBundles(node:{Kind:string;ID:string;Children?:unknown[]|null}){
   if(node.Kind!=="category"){expect(node.Kind).toBe("bundle");projectedIds.push(node.ID);}
   for(const child of node.Children??[])collectBundles(child as typeof node);
  }
  collectBundles(selectedBundles);expect(projectedIds.sort()).toEqual([...fixture.expectedIds].sort());
  const profiled=Bun.spawnSync([program,"--repo",selected,"--json","tree","monorepo",treeProfile.query],{cwd:root,env:{...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"json"},stdout:"pipe",stderr:"pipe",timeout:30000});
  expect(profiled.exitCode).toBe(0);
  const profile=JSON.parse(profiled.stderr.toString().trim());
  const phaseNames=profile.rows.map((row:{phase:string})=>row.phase);
  for(const name of treeProfile.expected)expect(phaseNames).toContain(name);
  const a=join(dir,"a.jsonl"),b=join(dir,"b.jsonl");run(root,["export",a]);run(selected,["export",b]);const outside=readFileSync(a,"utf8"),inside=readFileSync(b,"utf8");expect(outside).toBe(inside);const events=outside.trim().split("\n").map(line=>JSON.parse(line));const bundleIds=events.filter(row=>row.kind==="bundle.recorded").map(row=>row.id.split(":bundle:")[1]).sort();expect(bundleIds).toEqual([...fixture.expectedIds].sort());expect(new Ajv({strict:false}).validate({const:[...fixture.expectedIds].sort()},bundleIds)).toBe(true);
 }finally{rmSync(dir,{recursive:true,force:true});}
},30000);
