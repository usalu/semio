import {test,expect} from "bun:test";
import {join,resolve} from "node:path";
import {mkdtemp,mkdir,rm,readFile} from "node:fs/promises";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import corpus from "./🔣️.json";
import schema from "./📋️schema.json";
import {watchBuildChildArgumentsV1,watchCallbackV1} from "../🟦️.ts";
import watchSchema from "../🧬️schema/🔣️.json";
import scopeCorpus from "./native-scope.json";
import {nativeWatchScopeFrameV1} from "../🛰️native/🟦️.ts";
import {validateBuildTaskArgumentsV1} from "../../🟦️.ts";
import {createBuildBootstrapCapabilitiesV1} from "../../../📥️caller/📤️child/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../📥️caller/🟦️.ts";
import {registerBuildTestLawV1} from "@semio-tech/process/testing/invocation";
import {readIssuedScriptProcessEnvelopeV1,scriptProcessEnvironment,createIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {captureOwnedCommandResultV1} from "@semio-tech/process/execution";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../🧪️testing/🪪️native-birth/🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"build-targets-selection"});
const root=process.cwd();
test("native Watch scope preserves the admitted ASCII roots in the bounded frame",()=>{
 const ajv=new Ajv({strict:true});
 ajv.addSchema(watchSchema,"watch-scope");
 const validate=ajv.compile({$ref:"watch-scope#/definitions/NativeScope"});
 for(const {scope} of scopeCorpus.rows){
  expect(validate(scope)).toBe(true);
  const frame=nativeWatchScopeFrameV1(scope)!;
  expect(frame.readUInt32BE()).toBe(frame.length-4);
  expect(Boolean(frame[4])).toBe(scope.includeGlobal);
  const [selected,projects]=frame.subarray(5).toString("ascii").split("\n").map(group=>group?group.split("\0"):[]);
  expect(selected).toEqual(scope.selected);
  expect(projects).toEqual(scope.projectRoots);
 }
 expect(nativeWatchScopeFrameV1({selected:["."],projectRoots:[],includeGlobal:false})).toBeUndefined();
 expect(nativeWatchScopeFrameV1({selected:["a\nb"],projectRoots:[],includeGlobal:false})).toBeUndefined();
 expect(nativeWatchScopeFrameV1({selected:["src/é","src/app"],projectRoots:[],includeGlobal:false})?.subarray(5).toString()).toBe("src/app\n");
});

test("portable watch rejects missing callbacks before graph admission",()=>{
 const ajv=new Ajv({strict:true});expect(ajv.compile(schema)(corpus)).toBe(true);const program=ajv.compile(watchSchema.definitions.Program),db=new Database(":memory:");try{
  for(const row of corpus.watchGrammar){const result=db.query("select case when boundary is null then 0 else coalesce(length(json_extract(?1,'$['||(boundary+1)||']'))>0,0) end valid from (select min(cast(key as integer)) boundary from json_each(?1) where value='--')").get(JSON.stringify(row.args)) as {valid:number};expect(Boolean(result.valid)).toBe(row.valid);const boundary=row.args.indexOf("--");expect(boundary>=0&&program(row.args[boundary+1])).toBe(row.valid);expect(Boolean(watchCallbackV1(row.args))).toBe(row.valid);const validate=()=>validateBuildTaskArgumentsV1(row.args);if(row.valid)expect(validate).not.toThrow();else expect(validate).toThrow("Expected repo watch --projects=<projects> -- <command>");}
 }finally{db.close();}
});
test("portable watch declares exact literal and convenience descendants before birth",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(corpus)).toBe(true);const db=new Database(":memory:");try{
 for(const tool of ['nx','bazel'])for(const row of corpus.cases){
  const expected=(row.name==='direct'?db.query("select json_group_array(value) value from json_each(?1) where cast(key as integer)>(select cast(key as integer)+1 from json_each(?1) where value='--')").get(JSON.stringify(row.parent)):db.query("select json_array('run',replace(json_extract(?1,'$[1]'),':watch',':build'),'--output=stream') value").get(JSON.stringify(row.parent))) as {value:string};expect(JSON.parse(expected.value)).toEqual(row.child);
  const grant=await createBuildBootstrapCapabilitiesV1(root,row.parent,{...process.env,SEMIO_BUILD_TOOL:tool,SEMIO_SCRIPT_CAPABILITIES:undefined});expect(grant.launches).toContainEqual(['repo',...row.child]);for(const child of corpus.refused)expect(grant.launches).not.toContainEqual(['repo',...child]);
 }
 expect(watchBuildChildArgumentsV1(root,['repo',...corpus.cases[0]!.child])).toEqual(corpus.cases[0]!.child);expect(watchBuildChildArgumentsV1(root,['node','-e','repo run foreign:build'])).toBeUndefined();expect(watchBuildChildArgumentsV1(root,['/foreign/bun','repo','run','foreign:build'])).toBeUndefined();
 expect(watchBuildChildArgumentsV1(root,["repo","--repo",".","run","app:build","--",""])).toEqual(["run","app:build","--",""]);
 expect(watchBuildChildArgumentsV1(root,["repo","--repo=../different-checkout","run","app:build"])).toBeUndefined();
 expect(watchBuildChildArgumentsV1(root,["bun","repo","run","app:build"])).toBeUndefined();
 await expect(createBuildBootstrapCapabilitiesV1(root,['watch','--projects=app','--','repo','--tool=nx','run','app:build'],{...process.env,SEMIO_BUILD_TOOL:'bazel',SEMIO_SCRIPT_CAPABILITIES:undefined})).rejects.toThrow('cannot change');
 }finally{db.close();}
});

registerBuildTestLawV1("actual watch child retains Original bounds, coalesces events and drains cancellation","sdk-runtime",async original=>{
 const directory=await mkdtemp(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),'watch-authority-')),envelope=readIssuedScriptProcessEnvelopeV1(original),base=createNativeBuildCallerCapabilitiesV1(root,corpus.cases[0]!.parent,'bazel',process.env),native=(envelope.capabilities as any).native??base.native,capabilities=await createBuildBootstrapCapabilitiesV1(root,corpus.cases[0]!.parent,{...process.env,SEMIO_BUILD_TOOL:'bazel',SEMIO_SCRIPT_CAPABILITIES:JSON.stringify({...base,native})}),environment=scriptProcessEnvironment({...envelope,capabilities},{...process.env,SEMIO_BUILD_TOOL:'bazel',SEMIO_SCRIPT_CAPABILITIES:undefined});
 let failed=false;try{
  const childFunding=25000,parts:object[]=[];for(const mode of ['authority','authority-native','fault-error','fault-undefined','fault-overflow']){const own=join(directory,mode);await mkdir(own);const result=await captureOwnedCommandResultV1(process.execPath,[join(import.meta.dir,'📜️script.ts'),mode,own],root,{control:createIssuedResourceControlV1(original,"watch:actual-"+mode,childFunding),env:environment,output:{maximumBytes:262144,maximumLines:2048}});expect(result.status,result.stderr||mode).toBe(mode.startsWith('authority')?1:0);expect(result.signal).toBeNull();parts.push(JSON.parse(await readFile(join(own,'law-'+(mode.startsWith('authority')?mode:mode.slice(6))+'.json'),'utf8').catch(error=>{throw Error(result.stderr||String(error));})));}
  const receipt=Object.assign({},...parts);expect(receipt).toMatchObject({version:1,strictReceiver:true,coalesced:true,childrenDrained:true,parentActive:true,errorDrain:true,nativeObserved:true,undefinedPrimary:true,overflowRefused:true,cancelledChildRejected:true,policy:{...envelope.policy,maximumElapsedMilliseconds:childFunding},deadline:expect.any(Number),native});
 }catch(error){failed=true;throw error;}finally{try{await rm(directory,{recursive:true,force:true});}catch(error){if(!failed)throw error;}}
});
