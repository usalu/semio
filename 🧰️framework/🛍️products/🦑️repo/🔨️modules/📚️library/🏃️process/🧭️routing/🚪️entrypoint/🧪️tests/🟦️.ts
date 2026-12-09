/** 🧭️ Contract: the policy owner of a repository script is the script itself unless it names an owner module by a relative specifier; the resolution agrees with an independent `path.resolve` model. */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import Ajv from "ajv";
import workspaceSchema from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/📥️workspace.json" with {type:"json"};
import {ScriptRouter} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {policyOwnerUrl,runRepoScriptMain} from "../🟦️.ts";
import {SCRIPT_PROVIDERS_ENV} from "@semio-tech/process/packages/typescript/providers";
import nativeProviders from "../../../🦀️cargo/🛤️native/🏭️generated-sources/🧪️tests/🧫️fixtures/🔌️providers.json" with {type:"json"};

const script=pathToFileURL(resolve("/workspace/owner/📦️packages/🟦️typescript/📜️script.ts")).href;
const vectors:readonly (readonly [string|undefined,string])[]=[
 [undefined,script],
 ["../../🏗️builder/🛤️task-routes/🟦️.ts",pathToFileURL(resolve(dirname(fileURLToPath(script)),"../../🏗️builder/🛤️task-routes/🟦️.ts")).href],
 ["./🟦️.ts",pathToFileURL(resolve(dirname(fileURLToPath(script)),"./🟦️.ts")).href],
];
for(const [specifier,expected] of vectors)test("policy owner of "+String(specifier),()=>{expect(policyOwnerUrl(script,specifier)).toBe(expected);});

const receiptKeys=["SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_RECEIPT","SEMIO_SCRIPT_PROCESS_INVOCATION",SCRIPT_PROVIDERS_ENV] as const;
async function birth(environment:((root:string)=>Record<string,string>)|undefined):Promise<{observed:unknown;root:string;providers?:string}>{
 const router=new ScriptRouter(import.meta.dir),saved=receiptKeys.map(key=>process.env[key]);
 for(const key of receiptKeys)delete process.env[key];if(environment)Object.assign(process.env,environment(router.repoRoot));
 let observed:unknown;
 let providers:string|undefined;
 try{await runRepoScriptMain(router,import.meta.url,{beforeDispatch:(_argv,invocation)=>{observed=invocation.capabilities;providers=process.env[SCRIPT_PROVIDERS_ENV];return true;}});}
 finally{receiptKeys.forEach((key,index)=>{if(saved[index]===undefined)delete process.env[key];else process.env[key]=saved[index]!;});}
 return {observed,root:router.repoRoot,providers};
}

test("a direct repository script receives the same provider designation as a native producer",async()=>{
 const {providers}=await birth(undefined);
 expect(JSON.parse(providers??"null")).toEqual(nativeProviders);
});

test("a direct repository script receives the workspace declared by its router",async()=>{
 const validate=new Ajv().compile(workspaceSchema),{observed,root}=await birth(undefined);
 expect(validate(observed)).toBe(true);
 expect(observed).toEqual({workspaceRoot:root});
});

test("a direct repository script born in a command snapshot names the original checkout of its receipt",async()=>{
 const validate=new Ajv().compile(workspaceSchema),directory=mkdtempSync(join(tmpdir(),"entrypoint-origin-")),digest="sha256:"+"c".repeat(64);
 try{
  const {observed,root}=await birth(root=>{const file=join(directory,"receipt.json");writeFileSync(file,JSON.stringify({version:1,digest,liveRoot:"/original/checkout",snapshotRoot:root}));return {SEMIO_SOURCE_SNAPSHOT:digest,SEMIO_SOURCE_SNAPSHOT_RECEIPT:file};});
  expect(validate(observed)).toBe(true);
  expect(observed).toEqual({workspaceRoot:root,originalRoot:"/original/checkout"});
 }finally{rmSync(directory,{recursive:true,force:true});}
});
