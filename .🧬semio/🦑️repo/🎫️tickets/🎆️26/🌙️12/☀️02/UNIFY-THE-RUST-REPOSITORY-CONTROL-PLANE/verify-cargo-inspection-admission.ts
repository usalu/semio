import {strict as assert} from "node:assert";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=realpathSync(process.cwd()),ticket=import.meta.dirname;
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/📥️request";
const {
 cargoInspectionConfigurationV1,isolatedCargoInspectionAdmissionV1,withIsolatedCargoInspectionAdmissionV1,requireIsolatedCargoInspectionAdmissionV1,
}=await import(pathToFileURL(resolve(root,owner,"🔍️inspection/🛂️admission/🟦️.ts")).href);
const {readRepositoryCargoLaunchV1}=await import(pathToFileURL(resolve(root,owner,"🟦️.ts")).href);
const working=mkdtempSync(join(ticket,"🗑️generated","ci-"));
try{
 const manifest=join(working,"Cargo.toml"),cwd=root,relativeManifest=relative(cwd,manifest).replaceAll("\\","/");
 const original='[workspace]\n[package]\nname="isolated_metadata_probe"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n';
 writeFileSync(manifest,original);
 writeFileSync(join(working,"lib.rs"),"pub fn evidence() {}\n");
 const flags=["--store=isolated","--configuration=prototype","--","metadata","--offline","--locked","--no-deps","--format-version=1","--manifest-path",relativeManifest];
 const request=readRepositoryCargoLaunchV1(flags,{}),admitted=await isolatedCargoInspectionAdmissionV1(["cargo",...flags],root,cwd,{});
 assert(admitted);
 assert.equal(admitted.manifest,manifest);
 assert.equal(await requireIsolatedCargoInspectionAdmissionV1(root,cwd,request),undefined);
 assert.throws(()=>withIsolatedCargoInspectionAdmissionV1({...admitted},"test-grant",async()=>{}));
 let resume!:()=>void;
 const boundary=new Promise<void>(resolve=>{resume=resolve;});
 let late!:Promise<void>;
 await withIsolatedCargoInspectionAdmissionV1(admitted,"test-grant",async()=>{
  late=boundary.then(()=>assert.rejects(()=>requireIsolatedCargoInspectionAdmissionV1(root,cwd,request)));
  await Promise.resolve();
  assert.equal((await requireIsolatedCargoInspectionAdmissionV1(root,cwd,request)).cwd,cwd);
  await assert.rejects(()=>requireIsolatedCargoInspectionAdmissionV1(root,working,request));
  writeFileSync(manifest,original+'\n[workspace.metadata.semio.repository]\n');
  await assert.rejects(()=>requireIsolatedCargoInspectionAdmissionV1(root,cwd,request));
  writeFileSync(manifest,original);
 });
 resume();await late;
 assert.throws(()=>withIsolatedCargoInspectionAdmissionV1(admitted,"test-grant",async()=>{}));
 assert.equal(await requireIsolatedCargoInspectionAdmissionV1(root,cwd,request),undefined);
 assert(cargoInspectionConfigurationV1('[env]\nRUST_MIN_STACK="67108864"'));
 assert(!cargoInspectionConfigurationV1('[env]\nRUSTC_WRAPPER="external"'));
 assert(!cargoInspectionConfigurationV1('include=["outside.toml"]'));
 console.log("isolated cargo physical admission and concurrent Source fallback checked");
}finally{rmSync(working,{recursive:true,force:true});}
