import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {validateV4Evidence} from "./clipboard-apng-v4-evidence.ts";
const hash="a".repeat(64),ids=["20261213T210000000Z-1-a","20261213T210000001Z-2-b","20261213T210000002Z-3-c"];
const good:any={candidate:"clipboard-apng-v4",port:6196,receiptSha256:hash,artifactSha256:hash,cqReceiptSha256:hash,cqOuterRun:ids[0],cqInnerRun:ids[1],browserRun:ids[2],candidates:Array.from({length:10},(_,i)=>({path:"p"+i,base:hash,sha256:i<5?"b".repeat(64):hash})),nativeCheckPassed:true,browserPassed:true,cqInputsVerified:true,compilerInputsVerified:true,rawArtifactVerified:true,browserImportEn:true,browserImportDe:true,browserPasteEn:true,browserPasteDe:true,browserColorsLayersAndHistory:true,webAssetsVerified:true};
validateV4Evidence(good);
const cases=[
 ["missing checker",{...good,nativeCheckPassed:false}],
 ["missing import de",{...good,browserImportDe:false}],
 ["missing paste en",{...good,browserPasteEn:false}],
 ["missing colors",{...good,browserColorsLayersAndHistory:false}],
 ["wrong port",{...good,port:6195}],
 ["reused run",{...good,browserRun:ids[0]}],
 ["bad receipt",{...good,receiptSha256:""}],
 ["source duplicate",{...good,candidates:good.candidates.map((r:any,i:number)=>i===1?{...r,path:"p0"}:r)}],
 ["missing input verification",{...good,compilerInputsVerified:false}],
 ["wrong changed count",{...good,candidates:good.candidates.map((r:any)=>({...r,sha256:hash}))}],
];
const db=new Database(":memory:");db.run("create table cases(name text, rejected integer)");
for(const [name,value] of cases){assert.throws(()=>validateV4Evidence(value),name as string);db.run("insert into cases values(?,1)",[name]);}
assert.equal((db.query("select count(*) as n from cases where rejected=1").get() as any).n,cases.length);db.close();
console.log("Evidence shape fail-closed unit passed "+cases.length+" negative cases; synthetic values confer no authorization");
