import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {readOwnedBuildInvocationV1} from "../../../../🏗️build/📥️caller/🟦️.ts";
import callerSchema from "../../../../🏗️build/🧬️schema/📥️caller.json";
import {rootCommandFreshCapabilitiesV1} from "../../../🌱️birth/🟦️.ts";
import {rootCommandRegistryV1} from "../../../🗂️registry/🟦️.ts";
import {rootDevProcessMatrixArtifactDirectoryV1,rootDevProcessMatrixFreshCapabilitiesV1,rootDevProcessMatrixLaunchV1,rootDevProcessMatrixRequestV1,runProcessMatrixSourceArgumentsV1} from "../🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import {DevScript} from "../../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./process-matrix.json";
import ledger from "../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json";
import residents from "../../../../🏗️build/🌡️host-capacity/🛰️resident-servers/🔣️.json";
import remote from "../../../../🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🔣️.json";

const argv=["dev","process-matrix","--source-cut="+fixture.digest],root=process.cwd();

test("the retained Process renderer selection is exact and source-bound",()=>{
 const selected=["dev","playground","s","react","prototype","--serve-existing","--source-cut="+fixture.digest];
 expect(rootDevPlaygroundRequestV1(selected)).toMatchObject({variant:"s",renderer:"react",profile:"prototype",serveExisting:true,sourceCutDigest:fixture.digest});
 for(const altered of [[...selected.slice(0,-1),"--source-cut="+fixture.digest.toUpperCase()],[...selected.slice(0,4),"release",...selected.slice(5)],[...selected.slice(0,3),"wgpu",...selected.slice(4)],selected.filter(v=>v!=="--serve-existing")])expect(rootDevPlaygroundRequestV1(altered)).toBeNull();
});

test("the source selection reaches matrix birth before dispatch",async()=>{
 let called=0;
 await runProcessMatrixSourceArgumentsV1(root,argv,{}, {},async selected=>{
  called++;
  expect(selected).toEqual(argv);
  const original=await rootDevProcessMatrixFreshCapabilitiesV1(root,selected,{});
  expect(original && rootDevProcessMatrixLaunchV1(root,selected,original).digest).toBe(fixture.digest);
 });
 expect(called).toBe(1);
});

test("the Process matrix selection agrees with the independent SQLite grammar",()=>{
  const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.$defs.ProcessMatrixRequest);
  try{
    for(const row of fixture.cases){
      const request=[...row.prefix,...row.tail.map(flag=>flag.replace("<digest>",fixture.digest))];
      const oracle=db.query("select json_array_length(?1)=3 and json_extract(?1,'$[0]')='dev' and json_extract(?1,'$[1]')='process-matrix' and substr(json_extract(?1,'$[2]'),1,13)='--source-cut=' and length(json_extract(?1,'$[2]'))=77 and substr(json_extract(?1,'$[2]'),14) not glob '*[^0-9a-f]*' as accepted").get(JSON.stringify(request)) as {accepted:number|null};
      const admitted=rootDevProcessMatrixRequestV1(request);
      expect(Boolean(admitted)).toBe(Boolean(oracle.accepted));
      expect(Boolean(admitted)).toBe(row.accepted);
      if(admitted)expect(validate(admitted)).toBe(true);
    }
  }finally{db.close();}
});

test("the ordinary birth and dispatch require exactly the retained Hub and browser grants",async()=>{
  const original=await rootCommandFreshCapabilitiesV1(root,argv,{}) as NonNullable<Awaited<ReturnType<typeof rootDevProcessMatrixFreshCapabilitiesV1>>>;
  expect(new Ajv({strict:false}).validate(callerSchema,original)).toBe(true);
  const launch=rootDevProcessMatrixLaunchV1(root,argv,original);
  expect(launch.digest).toBe(fixture.digest);
  expect(launch.artifactDirectory).toBe(rootDevProcessMatrixArtifactDirectoryV1(root));
  expect(original.native.artifactDirectory).not.toBe(launch.artifactDirectory);
  expect(original.launches).toEqual([["repo",...argv],["repo","dev","hub",...launch.hubArgs],["repo","dev","playground","s","react","prototype","--serve-existing","--source-cut="+fixture.digest]]);
  const {artifacts,...authoring}=original;
  const issue=(draft:unknown)=>rootDevProcessMatrixFreshCapabilitiesV1(root,argv,{SEMIO_SCRIPT_CAPABILITIES:JSON.stringify(draft)});
  expect((await issue(authoring))?.artifacts).toBe(artifacts);
  await expect(issue({...authoring,artifacts:"/outside"})).rejects.toThrow("authoring capabilities refused");
  await expect(issue({...authoring,launches:original.launches.slice(0,2)})).rejects.toThrow("Exact retained Process matrix launch required");
  const registry=rootCommandRegistryV1();
  expect(registry.commands.find(row=>row.id==="dev")?.routes?.find(row=>row.segments.join(" ")==="process-matrix")?.requires).toBe("dependencies");
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:process-matrix",maximumElapsedMilliseconds:10000},original,Date.now()),async invocation=>{
    for(const selected of [argv,original.launches[1]!.slice(1),original.launches[2]!.slice(1)])expect(readOwnedBuildInvocationV1(root,invocation,selected).buildMode).toBe("release");
    expect(()=>readOwnedBuildInvocationV1(root,invocation,["run","@semio-tech/framework-os-dev:dev-s-wgpu-prototype"])).toThrow();
    const failure=new Error("child failure");
    class TestDevScript extends DevScript {
      protected async runProcessMatrixChildV1(actual: typeof launch): Promise<void> {
        expect(actual).toEqual(launch);
        throw failure;
      }
    }
    await expect(new TestDevScript(root,root,invocation).run(argv.slice(1))).rejects.toBe(failure);
  });
  const missingBrowser={...original,launches:original.launches.slice(0,2)};
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:process-matrix-refusal",maximumElapsedMilliseconds:10000},missingBrowser,Date.now()),async invocation=>{
    await expect(new DevScript(root,root,invocation).run(argv.slice(1))).rejects.toThrow("Exact retained Process matrix launch required");
  });
});

test("the Process artifact path is a declared cache ledger area and the capture reserve follows the capacity declarations",()=>{
 const protocol=schema.$defs.ProcessMatrixProtocol.const,root=Object.values(ledger.roots).filter(row=>protocol.artifactPath.join("/").startsWith(row.directory+"/")).sort((left,right)=>right.directory.length-left.directory.length)[0]!;
 const area=ledger.areas.filter(row=>ledger.roots[row.root as keyof typeof ledger.roots]===root&&protocol.artifactPath.join("/")===root.directory+"/"+(row as {directory?:string}).directory);
 expect(area.map(row=>row.id)).toEqual(["process-matrix"]);
 const priors=residents.rows.filter(row=>row.segments[0]==="dev").map(row=>(row as {priorMegabytes?:number}).priorMegabytes??0);
 expect(protocol.sourceCaptureReserveMegabytes).toBe(Math.max(...priors));
 expect(protocol.sourceCaptureReserveMegabytes).toBeLessThan(remote.registration.spec.memoryMegabytes);
});
