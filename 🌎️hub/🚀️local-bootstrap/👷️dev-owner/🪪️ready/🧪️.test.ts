import publicationCases from "./🔣️publication-cases.json";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import fixture from "./🧪️fixtures.json" with {type:"json"};
import schema from "./🧬️schema.json" with {type:"json"};
import {readRetainedHubReadyReceiptV1} from "./📋️data.ts";

test("owner receipt enforces closed identity without credentials",()=>{
 const good={...fixture,binaryPath:resolve("hub"),dataRoot:resolve("data")};
 const cases=[{value:good,accepted:true},{value:{...good,pid:1},accepted:false},{value:{...good,runId:"bad"},accepted:false},{value:{...good,sourceDigest:"0".repeat(63)},accepted:false},{value:{...good,origin:"http://localhost:8789"},accepted:false},{value:{...good,origin:"http://127.0.0.1:65536"},accepted:false},{value:{...good,binaryPath:"relative"},accepted:false},{value:{...good,dataRoot:"x".repeat(257)},accepted:false},{value:{...good,credential:"secret"},accepted:false}];
 const validate=new Ajv().compile(schema),db=new Database(":memory:");try{for(const row of cases){const json=JSON.stringify(row.value),shape=validate(row.value),sql=(db.query("select json_valid(?) and json_extract(?,'$.pid') > 1 and length(json_extract(?,'$.runId')) = 32 and length(json_extract(?,'$.sourceDigest')) = 64 and not exists(select 1 from json_each(?) where key = 'credential')").values(json,json,json,json,json)[0] as [number])[0];if(row.accepted){expect(shape).toBe(true);expect(sql).toBe(1);expect<unknown>(readRetainedHubReadyReceiptV1(row.value)).toEqual(row.value);}else expect(()=>readRetainedHubReadyReceiptV1(row.value)).toThrow();}}finally{db.close();}
});

test("receipt is consumed only inside matching live host, run, source and readiness scopes",async()=>{
 const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("ready.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withReadyRetainedHubReceiptV1");if(!fn)throw Error("ready owner missing");
 const guard=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="requireRetainedHubPublicationV1");if(!guard)throw Error("Publication guard missing");
 const code=ts.transpileModule((guard.getText(tree)+"\n"+fn.getText(tree)).replaceAll("export ",""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 const host={},run={child:{pid:42},runId:fixture.runId,port:8789},phase={},control={},context={binaryPath:resolve("hub"),dataRoot:resolve("data")},events:string[]=[];let ready=true;
 const expected={profileId:"profile",generationId:"1".repeat(64),bundleSha256:"2".repeat(64),currentSha256:"3".repeat(64),sourceCutDigest:fixture.sourceDigest},current={...expected};
 const ports={trustedBootstrapCurrent:()=>current,requireLocalHubRunHostV1:(h:unknown,r:unknown)=>{if(h!==host||r!==run)throw Error("foreign");events.push("host");},checkResourceLeaseControl:(c:unknown)=>{if(c!==control)throw Error("control");},waitForReadiness:async()=>{events.push("ready");if(!ready)throw Error("not ready");},withRetainedLocalHubSourceV1:async(h:unknown,c:unknown,body:Function)=>{expect([h,c]).toEqual([host,phase]);events.push("source");return body({digest:fixture.sourceDigest,root:"/test/source"});},withLocalHubRunTaskV1:async(r:unknown,body:Function)=>{expect(r).toBe(run);events.push("run");return body(control,context);},readRetainedHubReadyReceiptV1};
 const create=new Function(...Object.keys(ports),code+";return withReadyRetainedHubReceiptV1;")(...Object.values(ports));let calls=0;
 await create(host,run,phase,expected,async(receipt:unknown,actual:unknown,sourceRoot:unknown)=>{calls++;expect(sourceRoot).toBe("/test/source");expect(actual).toBe(control);expect<unknown>(receipt).toEqual({...fixture,binaryPath:context.binaryPath,dataRoot:context.dataRoot});});
 expect(events).toEqual(["host","source","run","host","ready","host"]);expect(calls).toBe(1);
 const db=new Database(":memory:");try{for(const row of publicationCases){if(row.changed===null)continue;const key=row.changed as keyof typeof current,prior=current[key];current[key]="f".repeat(64);const oracle=db.query("select json_extract(?1, ?3) = json_extract(?2, ?3)").values(JSON.stringify(expected),JSON.stringify(current),"$."+key)[0]![0];expect(Boolean(oracle)).toBe(row.accepted);await expect(create(host,run,phase,expected,async()=>{calls++;})).rejects.toThrow("Exact retained Hub publication required");current[key]=prior;}}finally{db.close();}expect(calls).toBe(1);
 ready=false;await expect(create(host,run,phase,expected,async()=>{calls++;})).rejects.toThrow("not ready");expect(calls).toBe(1);
 expect(()=>create({},run,phase,expected,async()=>{})).toThrow("foreign");
});

test("development owner publishes inside retained broker after readiness",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ready=source.indexOf("await waitForReadiness(run"),broker=source.indexOf("await withLocalSessionBrokerV1(run"),retained=source.indexOf("await withRetainedLocalHubSourceV1(host,actualPhase",broker),checked=source.indexOf("withReadyRetainedHubReceiptV1(host,run,actualPhase,expected",retained),emit=source.indexOf("console.log(RETAINED_HUB_READY_PREFIX_V1+");
 expect(ready).toBeGreaterThan(-1);expect(broker).toBeGreaterThan(ready);expect(retained).toBeGreaterThan(broker);expect(checked).toBeGreaterThan(retained);expect(emit).toBeGreaterThan(checked);expect(source.slice(checked,emit)).toContain("receipt.runId!==broker.record.runId");expect(source.slice(checked,emit)).toContain("receipt.sourceDigest!==source.digest");
});
