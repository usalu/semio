import {expect,test} from "bun:test";
import Ajv from "ajv";
import {availableParallelism,tmpdir} from "node:os";
import {existsSync,mkdirSync,mkdtempSync,rmSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {acquireCompilerCapacityLeaseV1,scriptCompilerAdmissionControlV1} from "../../🟦️.ts";
import {resourceLeasePathV1} from "../../../../🔒️leases/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../🎛️owned-execution/📥️capture/🟦️.ts";
import {scriptInvocationEnvironment} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../🧪️testing/📥️invocation/🟦️.ts";
declareBuildTestEnvelopeV1({owner:"test:compiler-capacity-inheritance",maximumElapsedMilliseconds:300000,capabilities:{}});
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import capacitySchema from "../../🧬️schema/🔣️.json";
import schema from "./🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

test("Unpaid inherited markers cannot enter while the actual parent owns every CPU",async()=>withBuildTestInvocationV1(async original=>{
 const control=scriptCompilerAdmissionControlV1(original,"test:unpaid-capacity-parent",30000),output=artifactOutput;
 mkdirSync(output,{recursive:true});const directory=mkdtempSync(join(output,"f-")),limits={maximumBytes:65536,maximumLines:128},oracle=new Ajv({strict:true}),validate=oracle.compile(schema.definitions.ChildResult);
 for(const row of fixture.authorityRefusals){expect(oracle.validate(schema.definitions.AuthorityRefusal,row)).toBe(true);let reads=0,refused=false;const copied=row.kind==="copy"?{...control}:{signal:control.signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};try{await acquireCompilerCapacityLeaseV1({request:{kind:"whole-host"},control:copied,get directory():string{reads++;throw Error("Unread effect directory required");},get environment():Readonly<Record<string,string|undefined>>{reads++;throw Error("Unread inherited effect environment required");}});}catch(error){refused=error instanceof Error&&error.message==="Live Original resource control issuance required";}expect(reads).toBe(row.expectedReads);expect(refused).toBe(row.expectedRefused);}
 for(const value of fixture.invalidResults){expect(validate(value)).toBe(false);expect(validateJsonSchemaSubset(schema.definitions.ChildResult,value).length).toBeGreaterThan(0);}
 const expected=fixture.expected;expect(oracle.compile(schema.definitions.Observation)(expected)).toBe(true);expect(validateJsonSchemaSubset(schema.definitions.Observation,expected)).toEqual([]);
 const parent=await acquireCompilerCapacityLeaseV1({request:{kind:"whole-host"},directory,control,environment:{}}),gate=resourceLeasePathV1(directory,capacitySchema.properties.resource.const),python=process.platform==="win32"?"python":"python3";
 const probe=async()=>{const result=await captureOwnedCommandResultV1(python,["-c","import sqlite3,sys\nd=sqlite3.connect(sys.argv[1],timeout=0)\ntry:\n d.execute('begin');d.execute('select resource from semio_resource_lease').fetchone();d.rollback()\n try:\n  d.execute('begin exclusive');print('free');d.rollback()\n except sqlite3.OperationalError as error:\n  if 'locked' not in str(error):raise\n  print('shared-busy')\nexcept sqlite3.OperationalError as error:\n if 'locked' not in str(error):raise\n print('exclusive-busy')\nfinally:d.close()",gate],process.cwd(),{control,output:limits});expect(result.status,result.stderr).toBe(0);expect(result.signal).toBeNull();return result.stdout.trim()==="exclusive-busy";};
 try{
  expect(parent.parallelism).toBe(availableParallelism());expect(parent.mode).toBe("exclusive");const parentExclusiveBefore=await probe();
  const result=await captureOwnedCommandResultV1(process.execPath,[fileURLToPath(new URL("./👷️child/📜️script.ts",import.meta.url)),directory],process.cwd(),{control,output:limits,env:scriptInvocationEnvironment(original,{...process.env,...fixture.environment})});
  expect(result.status,result.stderr).toBe(0);expect(result.signal).toBeNull();const child=JSON.parse(result.stdout);expect(validate(child),JSON.stringify(validate.errors)).toBe(true);expect(validateJsonSchemaSubset(schema.definitions.ChildResult,child)).toEqual([]);
  const observation={version:1,parentExclusiveBefore,parentExclusiveAfter:await probe(),childEntered:child.entered,childCoreDatabases:Array.from({length:availableParallelism()},(_,index)=>resourceLeasePathV1(directory,capacitySchema.definitions.Protocol.const.coreResourcePrefix+index)).filter(existsSync).length};
  expect(observation).toEqual(expected);
 }finally{parent.release();try{expect(await probe()).toBe(false);}finally{rmSync(directory,{recursive:true,force:true});}}
}),30000);

const artifactOutput=process.env.SEMIO_TEST_ARTIFACT_DIR??mkdtempSync(join(tmpdir(),"semio-capacity-"));if(process.env.SEMIO_TEST_ARTIFACT_DIR===undefined)process.once("exit",()=>{rmSync(artifactOutput,{recursive:true,force:true});});
/** 🧹️ Requires joined controlled telemetry before real compiler resource retirement. */
test("neutral actual compiler telemetry is finite and joined before CPU release",()=>{const root=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process"),telemetry=readFileSync(join(root,"📦️artifacts/🏗️native-build/📈️telemetry/🟦️.ts"),"utf8");expect(telemetry).toContain("startTelemetrySamplerV1");expect(telemetry).not.toContain("promisify(execFile)");const driver=readFileSync(join(root,"📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts"),"utf8");expect(driver).toContain("await stallWork");expect(driver).toContain('captureOwnedCommandResultV1("sample"');expect(driver).not.toContain('exec("sample"');expect(driver).not.toContain("void nonRustcBytes(");expect(driver).toContain("if(!stopped){stopped=true;stopReason=reason;}");});

/** 🧠️ Replays immutable platform DATA against independent schema and relational byte arithmetic. */
test("neutral finite telemetry memory DATA agrees with Ajv and SQLite",async()=>{const{parseMemoryCountersV1}=await import("../../../../📦️artifacts/🏗️native-build/📈️telemetry/🟦️.ts"),{default:schema}=await import("../../../../📦️artifacts/🏗️native-build/📈️telemetry/🧬️schema/🔣️.json"),{default:fixture}=await import("../../../../📦️artifacts/🏗️native-build/📈️telemetry/🧪️tests/🧫️fixtures/🔣️.json"),{Database}=await import("bun:sqlite"),db=new Database(":memory:");try{const validate=new Ajv({strict:true}).compile({...schema.definitions.MemoryCounters,definitions:schema.definitions});for(const row of fixture.memory){if(row.platform!=="darwin"&&row.platform!=="linux")throw Error("Closed platform DATA required");const actual=parseMemoryCountersV1(row.platform,row.first,row.second),oracle=db.query("select ?*? as availableBytes,?*? as swapUsedBytes,?*? as swappedOutBytes").get(row.availablePages,row.pageSize,row.swapUsed,row.swapScale,row.swappedPages,row.platform==="darwin"?row.pageSize:4096);expect(validate(actual)).toBe(true);expect(validateJsonSchemaSubset(schema.definitions.MemoryCounters,actual,schema)).toEqual([]);expect(actual).toEqual(row.expected);expect(oracle).toEqual(actual);}expect(()=>parseMemoryCountersV1("darwin","a".repeat(schema.definitions.Policy.const.maximumOutputBytes+1),"")).toThrow("Bounded telemetry");}finally{db.close();}});
