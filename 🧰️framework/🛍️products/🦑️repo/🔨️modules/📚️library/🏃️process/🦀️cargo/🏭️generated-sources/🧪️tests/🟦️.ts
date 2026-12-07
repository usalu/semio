import {describe,expect,test} from "bun:test";
import {dirname,join,resolve,sep} from "node:path";
import {generatedSourceProducersV1,prepareGeneratedSourcesV1,readGeneratorContractsV1} from "../🟦️.ts";

import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import ts from "typescript";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import {acknowledgeScriptInvocationSignalStopV1,withScriptInvocationSignalV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

declareBuildTestEnvelopeV1({owner:"cargo-generated-source-tests",maximumElapsedMilliseconds:10000,capabilities:{}});

const root=join(import.meta.dir,"../../../../../../../../..");
const styling="🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🦀️rust";

/** 🧪️ The ingress selects the styling token producer for every crate that compiles the generated tokens file.
 * @see ../🟦️.ts */
describe("generated source ingress preparation",()=>{
 test("a crate depending on the styling crate gets the styling token producer",()=>{
  const producers=generatedSourceProducersV1(root,join(root,styling,"Cargo.toml"));
  expect(producers.map(producer=>producer.id)).toContain("styling-tokens");
  const tokens=producers.find(producer=>producer.id==="styling-tokens")!;
  expect(tokens.args).toEqual(["./📜️script.ts","generate"]);
  expect(tokens.cwd).toBe(styling);
 });
 test("an icon consumer gets the owned asset producer",()=>{
  const icons="🧰️framework/🔨️modules/🖼️assets/🔣️icons/🧬️schema/📦️packages/🦀️rust";
  const contracts=readGeneratorContractsV1(root),assets=contracts["assets-build"]!;
  const producer=generatedSourceProducersV1(root,join(root,icons,"Cargo.toml"),{"assets-build":{...assets,ingressPreparation:true}}).find(row=>row.id==="assets-build");
  expect(producer?.target).toBe("@semio-tech/assets:build");
  expect(producer?.args).toEqual(["./📜️script.ts","build"]);
 });
 test("a contract without the opt-in flag is not prepared",()=>{
  const contracts=Object.fromEntries(Object.entries(readGeneratorContractsV1(root)).map(([id,contract])=>[id,{...contract,ingressPreparation:undefined}]));
  expect(generatedSourceProducersV1(root,join(root,styling,"Cargo.toml"),contracts)).toEqual([]);
 });
 test("a manifest outside the repository selects nothing",()=>{
  expect(generatedSourceProducersV1(root,"/nonexistent/Cargo.toml",readGeneratorContractsV1(root))).toEqual([]);
 });
 test("every ingress-prepared contract names a plain repo script target",()=>{
  for(const [id,contract] of Object.entries(readGeneratorContractsV1(root)))if(contract.ingressPreparation)expect(contract.nativeConsumers?.length,id).toBeGreaterThan(0);
 });
});

test("only physical owner scripts run on the already admitted runtime and inherit the Original",async()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
 mkdirSync(artifacts,{recursive:true});
 for(const row of fixture.cases){
  const area=realpathSync(mkdtempSync(join(artifacts,"gs-"))),workspace=join(area,"source"),manifest=join(workspace,"Cargo.toml"),output=join(area,"result");
  const save=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
  try{
   save(manifest,'[package]\nname="consumer"\nversion="0.0.0"\n');
   save(join(workspace,"src/lib.rs"),"");
   const script='import {writeFileSync} from "node:fs"; writeFileSync(process.env.PROBE, JSON.stringify({root:process.env.SEMIO_WORKSPACE_ROOT,cwd:process.cwd(),argv:process.argv.slice(2),runtime:process.execPath,original:JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION).policy.owner}));';
   for(const directory of [join(workspace,"generator"),join(workspace,"other"),join(area,"foreign")]){
    save(join(directory,"📋️project.json"),JSON.stringify({name:"generator",targets:{build:{executor:"repo:script",options:{cwd:row.cwd,command:"repo "+row.script+" build --literal=🧪"}}}}));
    save(join(directory,"generate.ts"),script);
    save(join(directory,"data.json"),"{}");
   }
   if(row.link==="owner")symlinkSync(join(workspace,"generator"),join(workspace,"alias"),process.platform==="win32"?"junction":"dir");
   if(row.link==="cwd")symlinkSync(join(workspace,"other"),join(workspace,"generator/alias"),process.platform==="win32"?"junction":"dir");
   if(row.link==="project"){
    rmSync(join(workspace,"generator/📋️project.json"));
    symlinkSync(join(workspace,"other/📋️project.json"),join(workspace,"generator/📋️project.json"),"file");
   }
   if(row.link==="script")symlinkSync(join(workspace,"other/generate.ts"),join(workspace,"generator/alias.ts"),"file");
   const owner=resolve(workspace,row.owner),cwd=resolve(workspace,row.cwd),file=resolve(cwd,row.script),project=join(owner,"📋️project.json");
   const physical=[owner,cwd,file,project].every(path=>resolve(ts.sys.realpath!(path))===path);
   expect(physical&&owner.startsWith(workspace+sep)&&(cwd===owner||cwd.startsWith(owner+sep))&&file.startsWith(cwd+sep)&&file.endsWith(".ts"),row.id).toBe(row.accepted);
   const contracts={probe:{ownership:"owned" as const,ingressPreparation:true,ownerPath:row.owner,target:"generator:build",nativeConsumers:["."],inputPatterns:[],outputRoots:[],reason:"Fixture"}};
   await withBuildTestInvocationV1(async original=>{
    const environment={...process.env,PATH:"",PROBE:output};
    const run=prepareGeneratedSourcesV1(original,workspace,manifest,environment,contracts);
    if(!row.accepted){await expect(run,row.id).rejects.toThrow();expect(existsSync(output),row.id).toBe(false);return;}
    await expect(run,row.id).resolves.toHaveLength(1);
    expect(JSON.parse(readFileSync(output,"utf8"))).toEqual({root:workspace,cwd:resolve(ts.sys.realpath!(cwd)),argv:["build","--literal=🧪"],runtime:process.execPath,original:original.policy.owner});

    const ready=join(area,"ready"),signal=new AbortController(),reason=Error("Generated source cancelled");
    save(file,'import {writeFileSync} from "node:fs"; writeFileSync(process.env.PROBE,String(process.pid)); setInterval(()=>{},1000);');
    await withScriptInvocationSignalV1(original,signal.signal,async invocation=>{
     const launched=prepareGeneratedSourcesV1(invocation,workspace,manifest,{...environment,PROBE:ready},contracts).then(()=>null,error=>error);
     try{
      const deadline=performance.now()+3000;
      while(!existsSync(ready)&&performance.now()<deadline)await Bun.sleep(10);
      expect(existsSync(ready)).toBe(true);
      const pid=Number(readFileSync(ready,"utf8"));
      expect(pid).toBeGreaterThan(0);
      signal.abort(reason);
      expect(await launched).toBe(reason);
      expect(()=>process.kill(pid,0)).toThrow();
     }finally{
      if(!signal.signal.aborted)signal.abort(reason);
      await launched;
      acknowledgeScriptInvocationSignalStopV1(invocation);
     }
    });
   });
  }finally{rmSync(area,{recursive:true,force:true});}
 }
});
