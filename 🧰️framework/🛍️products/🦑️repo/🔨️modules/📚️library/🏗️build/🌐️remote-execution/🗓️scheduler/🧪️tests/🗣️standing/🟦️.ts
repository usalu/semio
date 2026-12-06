import {stretchedBudgetMillisecondsV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import {expect,setDefaultTimeout,test} from "bun:test";
import {createHash} from "node:crypto";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSnapshotV1} from "../../🟦️.ts";
import type {RemoteExecutionDigestV1,RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";
import {checkoutTestPlatformV1,CHECKOUT_TEST_POLICY_V1} from "../../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";

/** 🗣️ Contract: the decline of a gate action pinned to one machine counts every compatible worker (the pin left out), names the pin, and gives every worker its reason in English and German, so one pinned attempt no longer reads as "1 compatible" for a fleet of fifteen. */
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
setDefaultTimeout(stretchedBudgetMillisecondsV1(20_000));

class Memory implements RemoteExecutionContentV1{
 blobs=new Map<string,Uint8Array>();results=new Map<string,Uint8Array>();
 put(bytes:Uint8Array):RemoteExecutionDigestV1{const digest={hash:sha(bytes),size:bytes.length};this.blobs.set(digest.hash,bytes);return digest;}
 async has(_:string,hash:string){return this.blobs.has(hash);}
 async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!this.blobs.has(digest.hash));}
 async read(_:string,digest:RemoteExecutionDigestV1){return this.blobs.get(digest.hash);}
 async stream(_:string,digest:RemoteExecutionDigestV1){const bytes=this.blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;}
 async write(_:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>){this.blobs.set(digest.hash,source instanceof Uint8Array?source:new Uint8Array());}
 async readActionResult(_:string,hash:string){return this.results.get(hash);}
 async writeActionResult(_:string,hash:string,bytes:Uint8Array){this.results.set(hash,bytes);}
 action(properties:{name:string;value:string}[]):RemoteExecutionDigestV1{
  const command=this.put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties}}));
  return this.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},salt:new TextEncoder().encode("s")}));
 }
}

const T="aaaaaaaaaaaaaaaa",format={name:CHECKOUT_TEST_POLICY_V1.property.format,value:CHECKOUT_TEST_POLICY_V1.property.formatValue};
const report=(origin:string,freeMegabytes:number):Parameters<RemoteExecutionSchedulerV1["acceptLoad"]>[0]=>({version:1,origin,platform:{key:`macos-arm64-${T}`,os:"macos",arch:"arm64",toolchain:T,target:"aarch64-apple-darwin"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes,load:1,headroom:true,wallMs:1_000_000,worker:{state:"idle",concurrency:2,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}}});

test("a gate action pinned to one machine is declined with every compatible worker counted, the pin named and each worker's reason, in both languages",async()=>{
 const events:string[]=[],memory=new Memory(),scheduler=new RemoteExecutionSchedulerV1({content:memory,unmatchedSeconds:30,lingerSeconds:0.05,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>1_000_000,onEvent:event=>events.push(`${event.stage} ${event.detail}`)});
 scheduler.acceptLoad(report("requester",9000));
 for(const origin of ["one","two","three"])scheduler.acceptLoad(report(origin,300));
 for(const [origin,os] of [["one","macos"],["two","macos"],["three","macos"],["four","linux"]] as const)scheduler.register({version:1,name:origin,host:"h",platform:"darwin-arm64",properties:[{name:"Arch",value:"arm64"},{name:"OSFamily",value:os},format,{name:"semio-pin",value:origin}],concurrency:2,sandbox:"isolated-root",runtime:"test",origin,capacity:{cores:8,memoryMegabytes:16384},confinement:"none",network:"unenforced"} as RemoteExecutionWorkerRegistrationV1);
 const action=memory.action([...checkoutTestPlatformV1([{name:"OSFamily",value:"macos"}],"requester","two","typecheck")]),rows:RemoteExecutionSnapshotV1[]=[];
 for await(const row of scheduler.execute({instance:"main",action,skipCacheLookup:false},new AbortController().signal))rows.push(row);
 const status=rows.at(-1)!.outcome!.status,declined=events.find(line=>line.startsWith("declined"))??"";
 expect(status.code).toBe(8);
 for(const text of [status.message,declined]){
  expect(text).toContain("4 workers, 3 compatible (pinned to two), 0 with headroom");
  expect(text).toContain("four: lacks OSFamily=macos (offers linux) / bietet OSFamily=macos nicht (hat linux)");
  expect(text).toContain("one, two, three: no report of the need / kein Bericht des Bedarfs");
 }
 expect(status.message).not.toContain("1 compatible");
});
