import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./prepared-energy-export.json" with {type:"json"};
import schema from "../🧬️.json" with {type:"json"};
import {preparedEnergySiteSelectionV1,rootDevBrowserFreshCapabilitiesV1} from "../🟦️.ts";

test("prepared Energy site request matches the independent schema and retains its exact Original",async()=>{
 const validate=new Ajv({strict:true}).compile(schema.$defs.PreparedEnergySiteSelectionV1);
 for(const row of fixture.cases){
  const actual=preparedEnergySiteSelectionV1(row.argv);
  expect(Boolean(actual),row.argv.join(" ")).toBe(row.accepted);
  if(actual){expect(validate(actual)).toBe(true);const original=await rootDevBrowserFreshCapabilitiesV1(process.cwd(),row.argv,{});expect(original?.buildMode).toBe("release");expect(original?.arguments).toEqual(["repo",...row.argv]);const env={SEMIO_BUILD_MODE:"release",SEMIO_SCRIPT_CAPABILITIES:JSON.stringify(original)};await expect(rootDevBrowserFreshCapabilitiesV1(process.cwd(),[...row.argv,"--descriptor","/tmp/other"],env)).rejects.toThrow();}
 }
});

test("the declared package owner loads without graph orchestration",async()=>{
 const {loadRootCommandOwnerV1}=await import("../../../../🗂️registry/🟦️.ts");
 const {Owner,packageRoot}=await loadRootCommandOwnerV1(process.cwd(),"dev",["energy-site-export"]);
 expect(Owner.name).toBe("PreparedEnergySiteScript");
 expect(packageRoot).toBe(require("node:path").join(process.cwd(),"🏢️semio-tech/🎡️play"));
});

test("Play rejects a changed descriptor before opening an owned bundle",async()=>{
 const {loadRootCommandOwnerV1}=await import("../../../../🗂️registry/🟦️.ts");
 const routing=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const argv=["dev","energy-site-export","/tmp/site","--descriptor","/tmp/energy"];
 const capabilities=await rootDevBrowserFreshCapabilitiesV1(process.cwd(),argv,{});
 const envelope=routing.createScriptProcessEnvelope(routing.readScriptPolicy({version:1,owner:"test:prepared-export",maximumElapsedMilliseconds:10000}),capabilities!,Date.now());
 const {Owner,packageRoot}=await loadRootCommandOwnerV1(process.cwd(),"dev",["energy-site-export"]);
 await routing.withScriptProcessEnvelope(envelope,async invocation=>{
  const {readOwnedBuildInvocationV1}=await import("../../../../../🏗️build/📥️caller/🟦️.ts");
  expect(readOwnedBuildInvocationV1(process.cwd(),invocation,argv).arguments).toEqual(["repo",...argv]);
  const owner=new Owner(packageRoot,process.cwd(),invocation);
  await expect(owner.run(["/tmp/site","--descriptor","/tmp/other"])).rejects.toBeDefined();
 });
});
