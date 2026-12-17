import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {tmpdir} from "node:os";
import {pathToFileURL} from "node:url";
import fixture from "./🔣️descriptor-inputs.json" with {type:"json"};

const workspace=process.cwd(),project=join(workspace,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json");
test("descriptor-only source projection excludes unrelated Wasm bindings",async()=>{
 const inputs=JSON.parse(readFileSync(project,"utf8")).targets["channel-version-descriptors-check"].inputs as string[];
 expect(inputs).not.toContain("default");expect(inputs).not.toContain("^default");
 const patterns=inputs.map(row=>row.replace("{workspaceRoot}/","")),scratch=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),root=mkdtempSync(join(scratch,"descriptor-inputs-"));
 try{
  for(const row of fixture.cases){const file=join(root,row.path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"");}
  const bootstrap=await import(pathToFileURL(resolve(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs")).href);await bootstrap.libraryBootstrap;
  const module=await import(pathToFileURL(resolve(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs")).href);
  const actual=await module.readBuildSourceInputMatchesV1([{patterns,compile:true,target:"check"}],root,{});
  const oracle=spawnSync("python3",["-I","-c","import fnmatch,json,sys; d=json.load(sys.stdin); print(json.dumps([any(fnmatch.fnmatchcase(x['path'],p) for p in d['patterns']) for x in d['cases']]))"],{input:JSON.stringify({patterns,cases:fixture.cases}),encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout) as boolean[];
  fixture.cases.forEach((row,index)=>{expect(actual.matched.has(row.path),row.path).toBe(expected[index]);expect(row.included,row.path).toBe(expected[index]);});
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);
