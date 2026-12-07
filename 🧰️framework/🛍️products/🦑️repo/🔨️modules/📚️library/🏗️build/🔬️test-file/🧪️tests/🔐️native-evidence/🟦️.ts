import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";
import {attachProvisionalCargoReceiptsV1} from "../../🧾️provisional/🟦️.ts";
import {runTestFileRoutesV1,testFileChildEnvironmentV1} from "../../🏃️run/🟦️.ts";
import {CARGO_PHASE_REQUEST_ENVIRONMENT_V1} from "../../🏃️run/🦀️cargo-phases/native.ts";
import {validateTestFileDocumentV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const evidence={version:1,platform:"linux",arch:"x64",snapshotDigest:"sha256:"+"a".repeat(64),source:{version:1,algorithm:"sha256-path-content-v1",digest:"b".repeat(64),files:5}};
const row={file:"a.rs",mode:"cargo",table:null,suite:"cargo-test",status:"passed",seconds:1,pass:2,fail:0,nativeEvidence:evidence};
const document=(value:unknown)=>({version:1,status:"passed",seconds:1,bail:false,counts:{passed:1,failed:0,skipped:0,notRun:0},files:[value]});
test("native evidence semantic vectors match an independent oracle",()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as Record<string,boolean>;
 for(const item of fixture.cases){const value=document({...row,...item.patch});expect(validateTestFileDocumentV1("Result",value).length===0,item.id).toBe(expected[item.id]);expect(expected[item.id],item.id).toBe(item.valid);}
});
test("native evidence schema matches an independent JSON Schema implementation",()=>{
 const ajv=new Ajv({strict:false}),validate=ajv.compile({...schema,$ref:"#/definitions/Result"});
 const samples=[document(row),document({...row,nativeEvidence:{...evidence,source:{...evidence.source,digest:"bad"}}}),document({...row,nativeEvidence:{...evidence,arch:""}}),document({...row,nativeEvidence:{...evidence,extra:true}})];
 for(const sample of samples)expect(validateTestFileDocumentV1("Result",sample).length===0).toBe(validate(sample));
});

test("provisional receipts refuse remote or substituted Cargo routes and scrub inherited requests",async()=>{
 const request="SEMIO_CARGO_RECEIPT_REQUEST",phase=CARGO_PHASE_REQUEST_ENVIRONMENT_V1;
 const env=testFileChildEnvironmentV1({[request]:"foreign",[phase]:"foreign"});
 expect(env[request]).toBeUndefined();expect(env[phase]).toBeUndefined();
 const callback=async()=>{},options={bail:false,json:true,language:"en" as const};
 await expect(runTestFileRoutesV1(".",[],options,{provisionalCargoReceipt:callback,remote:(()=>{}) as never})).rejects.toThrow();
 await expect(runTestFileRoutesV1(".",[],options,{provisionalCargoReceipt:callback,runSelection:(()=>{}) as never})).rejects.toThrow();
});

test("provisional Cargo references obey the same local passing semantics",()=>{
 const {nativeEvidence:_evidence,...base}=row,token="a".repeat(32),sha256="b".repeat(64),provisionalCargoReceipt={version:1,token,sha256,name:"cargo-provisional-"+token+"-"+sha256.slice(0,12)+".json"};
 for(const item of fixture.cases){const value=document({...base,provisionalCargoReceipt,...item.patch});expect(validateTestFileDocumentV1("Result",value).length===0,item.id).toBe(item.valid);}
 const mismatched=document({...base,provisionalCargoReceipt:{...provisionalCargoReceipt,name:"cargo-provisional-"+"c".repeat(32)+"-"+sha256.slice(0,12)+".json"}});expect(validateTestFileDocumentV1("Result",mismatched).length).toBeGreaterThan(0);
});

test("actual result attachment requires every passing local file and its same-token receipt",async()=>{
 const token="a".repeat(32),sha256="b".repeat(64),reply={version:1 as const,token,sha256,receipt:{}},ref={version:1 as const,token,sha256,name:"cargo-provisional-"+token+"-"+sha256.slice(0,12)+".json"},{nativeEvidence:_evidence,...base}=row,result=document(base) as never;
 const attached=await attachProvisionalCargoReceiptsV1(result,token,new Map([[base.file,reply]]),async()=>ref);expect(attached.files[0]!.provisionalCargoReceipt).toEqual(ref);
 await expect(attachProvisionalCargoReceiptsV1(result,token,new Map(),async()=>ref)).rejects.toThrow();
 await expect(attachProvisionalCargoReceiptsV1(result,"c".repeat(32),new Map([[base.file,reply]]),async()=>ref)).rejects.toThrow();
 await expect(attachProvisionalCargoReceiptsV1(document({...base,shared:true}) as never,token,new Map([[base.file,reply]]),async()=>ref)).rejects.toThrow();
});

test("test-file exposes its owned command boundary",()=>{expect(typeof runTestFileCliV1).toBe("function");});
