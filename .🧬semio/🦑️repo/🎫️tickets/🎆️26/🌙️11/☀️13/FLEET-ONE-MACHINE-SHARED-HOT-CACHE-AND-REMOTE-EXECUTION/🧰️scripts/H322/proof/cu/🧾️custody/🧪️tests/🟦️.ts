import{registerBuildTestLawV1}from"@semio-tech/process/testing/invocation";
import{nativeCallerPhaseV1}from"../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import{cargoPreparationControlV1}from"../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {resolve,join,dirname,relative} from "node:path";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import{cargoPreparationSourceOracleV1}from"./🔭️oracle/🟦️.ts";
import {boundCargoDiagnosticV1,cargoPreparationInputV1,cargoPreparationProgramRootV1,cargoPreparationProgramSourcesV1,admitCargoPreparationObservationV1,assertCargoPreparationObservationCurrentV1,readCargoPreparationObservationFileV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json";

test("directory custody records link membership without admitting the linked owner",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"cu-"));
 try{
  const source=join(root,"source"),dependency=join(root,"dependency"),link=join(source,"node_modules");
  mkdirSync(source);mkdirSync(dependency);writeFileSync(join(source,"manifest.json"),"{}");
  const before=cargoPreparationInputV1(root,source,"directory");
  symlinkSync(dependency,link,process.platform==="win32"?"junction":"dir");
  const observed=cargoPreparationInputV1(root,source,"directory");
  const expected=new Bun.CryptoHasher("sha256").update(JSON.stringify([["manifest.json","file"],["node_modules","symlink"]])).digest("hex");
  expect(observed.sha256).toBe(expected);expect(observed.sha256).not.toBe(before.sha256);
  writeFileSync(join(dependency,"manifest.json"),"{}");
  expect(cargoPreparationInputV1(root,source,"directory")).toEqual(observed);
  expect(()=>cargoPreparationInputV1(root,join(link,"manifest.json"),"file")).toThrow("follows a symlink");
 }finally{rmSync(root,{recursive:true,force:true});}
});

registerBuildTestLawV1("Cargo custody actual preparation program binds distinct fixture and tracked defining roots without source copies","caller-birth",async original=>{
 const control=cargoPreparationControlV1(nativeCallerPhaseV1(original,process.cwd(),createIssuedResourceControlV1(original,"custody:actual",0)));
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts)throw Error("Explicit custody artifact root required");const root=join(artifacts,"r"),sourceRoot=process.cwd(),custody=fileURLToPath(new URL("../🟦️.ts",import.meta.url)),producer=fileURLToPath(new URL("../../📜️script.ts",import.meta.url)),entry=join(root,"📜️script.ts");mkdirSync(root,{recursive:true});writeFileSync(entry,fixture.program.replace("{CUSTODY}",JSON.stringify(custody.replaceAll("\\","/"))));
 const bytes=readFileSync(entry),row={version:1,root,sourceRoot,script:entry,command:fixture.command,sources:[{path:entry,kind:"file",sha256:createHash("sha256").update(bytes).digest("hex")}],resolverInputs:[],inputs:[],outputs:[],resolutions:[]},validate=new Ajv({strict:true}).addSchema(schema).getSchema(`${schema.$id}#/$defs/CargoPreparationObservationV1`)!;expect(validate(row),JSON.stringify(validate.errors)).toBe(true);for(const key of fixture.missing){const changed:Record<string,unknown>={...row};delete changed[key];expect(validate(changed)).toBe(false);}
 const expected=await cargoPreparationSourceOracleV1(sourceRoot,[entry,producer],join(root,"esbuild"));const program=await cargoPreparationProgramSourcesV1(root,entry,control);expect(program.sourceRoot).toBe(sourceRoot);expect<unknown>(program.sources.map(source=>source.path).sort()).toEqual(expected);for(const source of program.sources)expect(source.sha256).toBe(new Bun.CryptoHasher("sha256").update(readFileSync(source.path)).digest("hex"));const observed=admitCargoPreparationObservationV1({...row,...program});await assertCargoPreparationObservationCurrentV1(observed,control);expect(program.resolverInputs.some(input=>dirname(input.path)===sourceRoot)).toBe(true);expect(program.sources.some(source=>source.path===custody)).toBe(true);
});

test("dependency code below the declared machine state directory is admitted under it, anything else outside the roots is refused",()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"dp-")),root=join(base,"overlay"),state=join(base,"state"),previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  const dependency=join(state,"b","j","gen","node_modules","pkg","index.js"),other=join(state,"b","j","gen","own.js");
  mkdirSync(root);mkdirSync(dirname(dependency),{recursive:true});writeFileSync(dependency,"");writeFileSync(other,"");writeFileSync(join(root,"own.ts"),"");
  delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  expect(()=>cargoPreparationProgramRootV1(root,root,dependency)).toThrow("escapes");
  process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
  expect(cargoPreparationProgramRootV1(root,root,dependency)).toBe(state);
  expect(cargoPreparationProgramRootV1(root,root,join(root,"own.ts"))).toBe(root);
  expect(()=>cargoPreparationProgramRootV1(root,root,other)).toThrow("escapes");
  expect(()=>cargoPreparationProgramRootV1(root,root,join(base,"elsewhere","node_modules","x.js"))).toThrow("escapes");
 }finally{if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;rmSync(base,{recursive:true,force:true});}
});

test("bounded Cargo diagnostics keep the error head and the tail",()=>{
 const text="error: failed to select a version\n"+"x".repeat(10000)+"\nlast cause";
 const bounded=boundCargoDiagnosticV1(text);
 expect(bounded.startsWith("error: failed to select a version")).toBe(true);
 expect(bounded.endsWith("last cause")).toBe(true);
 expect(bounded.length).toBeLessThan(4300);expect(bounded).toContain("characters omitted");
 expect(boundCargoDiagnosticV1("short")).toBe("short");
});

test("a recipe that ends without publishing its custody is named with its script and command in both languages, a published file is read, and any other read failure stays as it is",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"cu-"));
 try{
  const file=join(root,"run","abc.json");
  let message="";try{readCargoPreparationObservationFileV1(file,"/w/schema/script.ts",["generate"]);}catch(error){message=(error as Error).message;}
  expect(message).toContain("finished without publishing its custody: /w/schema/script.ts generate");expect(message).toContain("endete ohne seine Obhut zu veröffentlichen: /w/schema/script.ts generate");expect(message).not.toContain("ENOENT");
  mkdirSync(join(root,"run"));writeFileSync(file,JSON.stringify({version:1}));
  expect(readCargoPreparationObservationFileV1(file,"s",[])).toEqual({version:1});
  expect(()=>readCargoPreparationObservationFileV1(join(root,"run"),"s",[])).toThrow("EISDIR");
 }finally{rmSync(root,{recursive:true,force:true});}
});

// proof build 1795987649.096609: a result is never reused for another build of the siblings this file reads
