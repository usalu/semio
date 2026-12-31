/** 🚧️ Law: a checkout test on a worker runs inside the fence or not at all. The profile closes writes outside the run, secrets, the live text of changed files and the service manager; the environment is an allow-list; a machine without the fence refuses; the answer says it was fenced and what the fence did; a test that needs a sandbox of its own is unmet, not red.
 * One case runs the real `sandbox-exec`; inside another sandbox or off macOS it is skipped and says so.
 * @see ../../🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testScratchRootV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {checkoutTestUnmetOfV1} from "../../../🔌️client/🟦️.ts";
import type {RemoteExecutionCheckoutTestsV1} from "../../../👷️worker/🟦️.ts";
import * as fence from "../../🟦️.ts";
import cases from "./🔣️.json";

const folder=mkdtempSync(join(testScratchRootV1("rexec-checkout-fence"),"scratch-"));
afterAll(()=>rmSync(folder,{recursive:true,force:true}));
const links=Object.entries(cases.links).sort(([left],[right])=>right.length-left.length);
const real=(path:string):string=>{const found=links.find(([link])=>path===link||path.startsWith(link+"/"));return found?found[1]+path.slice(found[0].length):path;};
const rulesOf=(input:(typeof cases.rules)[number]["input"])=>fence.checkoutFenceRulesV1(input as Parameters<typeof fence.checkoutFenceRulesV1>[0],real);
const judged=(row:(typeof cases.judgements)[number])=>fence.checkoutFenceJudgeV1({exitCode:row.exitCode,stdout:row.stdout,stderr:row.stderr,cwd:"/Users/ada/.l/w-abc",rules:rulesOf({kind:"tests",checkout:"/Users/ada/checkout",state:"/Users/ada/checkout/.cache",home:"/Users/ada",capacity:"/Users/ada/Library/Caches/semio/host-capacity",temporary:"/private/tmp/semio-fence-1",copy:"/Users/ada/.l/w-abc",changed:row.changed} as never)},real);
const entryOf=(text:string|null)=>fence.checkoutTestFenceOfV1({auxiliary_metadata:text===null?[]:[{type_url:fence.CHECKOUT_FENCE_POLICY_V1.typeUrl,value:new TextEncoder().encode(text)}]});

test("the case table and the independent model agree",()=>{
 const run=spawnSync(testPythonV1()!,["-I",join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🔣️.json"),join(import.meta.dirname,"../../🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 const model=JSON.parse(run.stdout);
 expect(model.rules).toEqual(Object.fromEntries(cases.rules.map(row=>{const rules=rulesOf(row.input);return[row.id,{rules,profile:fence.checkoutFenceProfileV1(rules)}];})));
 expect(model.environment).toEqual(Object.fromEntries(cases.environment.map(row=>[row.id,row.expected])));
 expect(model.kinds).toEqual(Object.fromEntries(cases.kinds.map(row=>[row.id,row.kind])));
 expect(model.refusals).toEqual(Object.fromEntries(cases.refusals.map(row=>[row.id,row.text])));
 expect(model.judgements).toEqual(Object.fromEntries(cases.judgements.map(row=>[row.id,{violations:row.violations,unjudged:row.unjudged}])));
 expect(model.answers).toEqual(Object.fromEntries(cases.answers.map(row=>[row.id,{read:row.read,official:row.official}])));
});

for(const row of cases.rules)test(`profile: ${row.id}`,()=>{
 const rules=rulesOf(row.input),profile=fence.checkoutFenceProfileV1(rules);
 expect([rules.writable,rules.changed,rules.identities]).toEqual([row.writable,row.changed,row.identities]);
 for(const line of row.lines)expect(profile).toContain(line);
 expect(profile.includes("SIGKILL")).toBe(row.changed.length>0);
});

for(const row of cases.environment)test(`environment: ${row.id}`,()=>{expect(fence.checkoutFenceEnvironmentV1(row.environment,"/private/tmp/run")).toEqual(row.expected);});

for(const row of cases.kinds)test(`kind: ${row.id}`,()=>{expect(fence.checkoutFenceKindV1(row.request)??null).toBe(row.kind);});

for(const row of cases.refusals)test(`refusal: ${row.id}`,async()=>{
 const said=await fence.checkoutFenceRefusalV1({platform:row.platform,profile:"(version 1)",prove:async()=>row.answer==="confines"?{kind:"confines"}:{kind:row.answer as "refused"|"slow",detail:"exit 71"}});
 expect(said).toBe(row.text===null?undefined:fence.checkoutFenceTextV1(row.text as "probe"|"platform",row.text==="probe"?"exit 71":row.platform));
});

for(const row of cases.judgements)test(`judgement: ${row.id}`,()=>{
 const found=judged(row);
 expect([found.violations,found.unjudged??null]).toEqual([row.violations,row.unjudged] as never);
 const lines=fence.checkoutFenceLinesV1(found);
 for(const violation of found.violations)for(const path of violation.paths)expect(lines).toContain(path);
 expect(lines===""||lines.includes("[fence]")).toBe(true);
});

for(const row of cases.answers)test(`answer: ${row.id}`,()=>{
 expect([entryOf(row.entry)!==undefined,fence.checkoutTestOfficialV1(entryOf(row.entry))]).toEqual([row.read,row.official]);
});

const bytes=(value:unknown)=>new TextEncoder().encode(JSON.stringify(value));
/** 🎭️ Checkout tests that would run one command and answer with what reached their `finish`. */
const inner=(seen:{stderr:string;disposed:number}):RemoteExecutionCheckoutTestsV1=>({properties:[],begin:async()=>({kind:"run",argv:["repo","test-file"],env:{PATH:"/usr/bin",SEMIO_FLEET_TOKEN:"t",[fence.CHECKOUT_FENCE_POLICY_V1.environment.state]:join(folder,"checkout",".cache")},cwd:folder,nonce:"0".repeat(32),origin:"g1-x",dispose:()=>{seen.disposed++;},async finish(streams){seen.stderr=new TextDecoder().decode(streams.stderr);return{exitCode:streams.exitCode,stderr:streams.stderr,stdout:bytes({version:1,origin:"g1-x",cut:{},result:{}})};}})});
const fenced=(seen:{stderr:string;disposed:number},platform:string="darwin")=>fence.fencedCheckoutTestsV1(inner(seen),{root:join(folder,"checkout"),platform,temporaryParent:folder,home:join(folder,"home"),prove:async()=>({kind:"confines"})});

test.skipIf(process.platform==="win32")("a fenced run starts in the sandbox with the allowed environment and its answer says so",async()=>{
 const seen={stderr:"",disposed:0},begun=await fenced(seen).begin(bytes({file:"a.ts"}),new AbortController().signal);
 if(begun.kind!=="run")throw Error(begun.message);
 expect([begun.argv[0],begun.argv[1],...begun.argv.slice(3)]).toEqual([fence.CHECKOUT_FENCE_POLICY_V1.launcher,"-p","repo","test-file"]);
 expect(begun.env.SEMIO_FLEET_TOKEN).toBeUndefined();
 const temporary=begun.env.TMPDIR!;
 expect(existsSync(temporary)).toBe(true);
 const answer=await begun.finish({exitCode:0,stdout:new Uint8Array(0),stderr:new Uint8Array(0)});
 expect(fence.checkoutTestOfficialV1(fence.checkoutTestFenceOfV1({auxiliary_metadata:answer.auxiliary!}))).toBe(true);
 begun.dispose();
 expect([existsSync(temporary),seen.disposed]).toEqual([false,1]);
});

test.skipIf(process.platform==="win32")("a test that needs a sandbox of its own is answered as unmet, never as red",async()=>{
 const seen={stderr:"",disposed:0},begun=await fenced(seen).begin(bytes({file:"a.ts"}),new AbortController().signal);
 if(begun.kind!=="run")throw Error(begun.message);
 const answer=await begun.finish({exitCode:1,stdout:new Uint8Array(0),stderr:new TextEncoder().encode("sandbox-exec: sandbox_apply: Operation not permitted\n")});
 expect([answer.exitCode,checkoutTestUnmetOfV1(answer.stdout)?.unmet]).toEqual([0,[{kind:"condition",id:"own-sandbox"}]]);
 expect(seen.stderr).toContain("cannot be judged here");
 expect(seen.stderr).toContain("hier nicht beurteilbar");
 begun.dispose();
});

test("a host without the fence refuses checkout tests and passes every other request on",async()=>{
 const seen={stderr:"",disposed:0},refused=await fenced(seen,"linux").begin(bytes({file:"a.ts"}),new AbortController().signal);
 expect([refused.kind,refused.kind==="refuse"&&refused.reason]).toEqual(["refuse","not-ready"]);
 expect(refused.kind==="refuse"&&refused.message).toContain("macOS");
 const operation=await fenced(seen,"linux").begin(bytes({kind:"operation",operation:{id:"cargo carried"}}),new AbortController().signal);
 expect(operation.kind==="run"&&operation.argv).toEqual(["repo","test-file"]);
});

const inside=process.platform!=="darwin"||spawnSync(fence.CHECKOUT_FENCE_POLICY_V1.launcher,["-p","(version 1)(allow default)","/usr/bin/true"]).status!==0;
if(inside)console.warn("SKIPPED: the real sandbox-exec case needs macOS outside any other sandbox / ÜBERSPRUNGEN: der Fall mit der echten sandbox-exec braucht macOS außerhalb jeder anderen Sandbox");
test.skipIf(inside)("the real sandbox keeps the run inside its fence",()=>{
 const at=(...path:string[])=>join(folder,"real",...path);
 for(const path of ["checkout","copy","tmp","home/.ssh"])mkdirSync(at(path),{recursive:true});
 for(const path of ["checkout/changed.txt","checkout/other.txt","home/.ssh/id"])writeFileSync(at(path),"live\n");
 const rules=fence.checkoutFenceRulesV1({kind:"tests",checkout:at("checkout"),state:at("checkout",".cache"),home:at("home"),capacity:at("capacity"),temporary:at("tmp"),copy:at("copy"),changed:["changed.txt"]});
 const run=(script:string)=>spawnSync(fence.CHECKOUT_FENCE_POLICY_V1.launcher,["-p",fence.checkoutFenceProfileV1(rules),"/bin/sh","-c",script],{cwd:at("copy"),encoding:"utf8"});
 expect(run("echo a > own && cat ../checkout/other.txt && /bin/ps -p $$ >/dev/null").status).toBe(0);
 const refused=run("echo a > ../checkout/new; cat ../home/.ssh/id; /bin/launchctl version");
 expect(refused.status).not.toBe(0);
 expect(existsSync(at("checkout","new"))).toBe(false);
 expect(refused.stdout).toBe("");
 expect(fence.checkoutFenceJudgeV1({exitCode:refused.status!,stdout:refused.stdout,stderr:refused.stderr,cwd:at("copy"),rules}).violations.map(row=>row.rule).sort()).toEqual(["secret","service-manager","write"]);
 const ended=run("cat ../checkout/changed.txt; exit $?");
 expect([ended.status,ended.stdout]).toEqual([137,""]);
});

