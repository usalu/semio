/** 🚧️ Law: what a finished checkout run says beside its streams reaches the requester: the worker puts the auxiliary entries of `finish` (the fence of the run) into the metadata of the action result.
 * @see ../../🟦️.ts, ../../../🚀️offload/🔬️checkout-test/🚧️fence/🟦️.ts */
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testScratchRootV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {decodeProtobufV1,encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1} from "../../../🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutTestProgramV1} from "../../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {executeRemoteExecutionActionV1} from "../../🟦️.ts";

const folder=mkdtempSync(join(testScratchRootV1("rexec-fenced-answer"),"scratch-"));
afterAll(()=>rmSync(folder,{recursive:true,force:true}));
const blobs=new Map<string,Uint8Array>();
const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:createHash("sha256").update(bytes).digest("hex"),size:bytes.length};blobs.set(digest.hash,bytes);return digest;};
const wire=(digest:RemoteExecutionDigestV1)=>({hash:digest.hash,size_bytes:digest.size});
const content={has:async(_:string,hash:string)=>blobs.has(hash),missing:async(_:string,digests:readonly RemoteExecutionDigestV1[])=>digests.filter(digest=>!blobs.has(digest.hash)),read:async(_:string,digest:RemoteExecutionDigestV1)=>blobs.get(digest.hash),stream:async(_:string,digest:RemoteExecutionDigestV1)=>{const bytes=blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;},write:async(_:string,digest:RemoteExecutionDigestV1,source:Uint8Array)=>{blobs.set(digest.hash,source);},readActionResult:async()=>undefined,writeActionResult:async()=>{}} as unknown as RemoteExecutionContentV1;

test("the answer of a checkout run carries the auxiliary entry its finish gave",async()=>{
 const [directory,name]=CHECKOUT_TEST_POLICY_V1.request.path.split("/") as [string,string],file=put(new TextEncoder().encode("{}"));
 const sub=put(encodeProtobufV1(REAPI_V1.directory,{files:[{name,digest:wire(file),is_executable:false}],directories:[],symlinks:[]})),root=put(encodeProtobufV1(REAPI_V1.directory,{files:[],directories:[{name:directory,digest:wire(sub)}],symlinks:[]}));
 const command=put(encodeProtobufV1(REAPI_V1.command,{arguments:[checkoutTestProgramV1()],environment_variables:[],output_files:[],output_directories:[],output_paths:[],working_directory:""})),action=put(encodeProtobufV1(REAPI_V1.action,{command_digest:wire(command),input_root_digest:wire(root)}));
 const entry={type_url:"type.semio.dev/checkout-test-fence",value:new TextEncoder().encode(JSON.stringify({version:1,fenced:true,violations:[]}))};
 const checkoutTests={properties:[],begin:async()=>({kind:"run",argv:[process.execPath,"-e","0"],env:{},cwd:folder,nonce:"0".repeat(32),origin:"g1-x",dispose(){},finish:async(streams:object)=>({...streams,auxiliary:[entry]})})};
 const done=await executeRemoteExecutionActionV1({instance:"main",action,timeoutSeconds:60,content,directory:folder,workerName:"w",sandbox:{name:"isolated-root",available:()=>true,wrap:(spec:{argv:readonly string[];env:Readonly<Record<string,string>>;cwd:string})=>spec},materialize:"copy",inlineOutputBytes:1024,signal:new AbortController().signal,lower:()=>{},checkoutTests} as never);
 expect(done.outcome,done.status.message).toBe("completed");
 const metadata=decodeProtobufV1(REAPI_V1.actionResult,done.actionResult!).execution_metadata as {auxiliary_metadata:{type_url:string;value:Uint8Array}[]};
 expect(metadata.auxiliary_metadata.filter(row=>row.type_url===entry.type_url).map(row=>new TextDecoder().decode(row.value))).toEqual(['{"version":1,"fenced":true,"violations":[]}']);
},30_000);

