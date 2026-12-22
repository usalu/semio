/** 🟢️ Contract: the choice of a green generation follows the schema (receipts of the host class that passed their smoke, within the age and the floor, built under the needed contracts, newest first), receipts are read from the group store only when well-formed, and the contract digests are stable. The selection equals an independent Python model.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1,greenPayloadIdentityV1,greenReceiptTextV1,greenReceiptValidV1,greenReceiptVerifiedV1,greenReceiptsV1,greenSelectV1,greenSignV1,greenTripleV1,greenVerifiedV1,type GreenReceiptV1} from "../🟦️.ts";
import {greenContractDigestV1,greenContractsV1} from "../📜️contracts/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",roots:string[]=[],repoRoot=fileURLToPath(import.meta.url).split("/🧰️framework/")[0]!,triple="aarch64-apple-darwin",DAY=86400000;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

const digest=(text:string):string=>createHash("sha256").update(text).digest("hex"),digests=(row:Record<string,string>):Record<string,string>=>Object.fromEntries(Object.entries(row).map(([path,text])=>[path,digest(text)]));
const hex=(seed:number)=>(seed.toString(16).padStart(2,"0")).repeat(32);
const receipt=(seed:number,over:Partial<GreenReceiptV1>={}):GreenReceiptV1=>({version:1,triple,kind:"native-repo",name:"repo-release",sourceClosure:hex(1),identity:"id",toolchain:"tc",generation:hex(seed),binary:{name:"repo",sha256:hex(seed+100),bytes:1},release:{name:"r",sha256:hex(seed+200),bytes:1},smoke:{help:true,toolDispatch:true},contracts:{a:hex(9)},publishedAtMs:10*DAY+seed,publisher:"g1-m01",signature:{origin:"g1-m01",value:`sig-${seed}`},...over});

test("a receipt validates against the schema and a malformed one does not",()=>{
 const ajv=new Ajv({strict:false}),{$id:_id,...body}=schema as Record<string,unknown>,validate=ajv.compile({...body,$ref:"#/definitions/Receipt"}),good=receipt(3);
 expect(validate(good),JSON.stringify(validate.errors)).toBe(true);
 expect(greenReceiptValidV1(good)).toBe(true);
 expect(validate({...good,extra:1})).toBe(false);
 expect(validate({...good,triple:"x"})).toBe(false);
 expect(greenReceiptValidV1({...good,generation:"zz"})).toBe(false);
});

test("the selection equals an independent Python model on a table of situations",async()=>{
 const now=11*DAY,rows=[
  {name:"none",receipts:[],installed:undefined},
  {name:"newest wins",receipts:[receipt(1),receipt(2),receipt(3)]},
  {name:"other triple",receipts:[receipt(1,{triple:"x86_64-unknown-linux-gnu"})]},
  {name:"red smoke",receipts:[receipt(1,{smoke:{help:true,toolDispatch:false}}),receipt(2,{smoke:{help:false,toolDispatch:true}})]},
  {name:"too old",receipts:[receipt(1,{publishedAtMs:now-8*DAY})]},
  {name:"other contracts",receipts:[receipt(1,{contracts:{a:hex(8)}}),receipt(2)]},
  {name:"installed is newest",receipts:[receipt(1),receipt(2)],installed:hex(102)},
  {name:"installed is older",receipts:[receipt(1),receipt(2)],installed:hex(101)},
 ] as {name:string;receipts:GreenReceiptV1[];installed?:string}[];
 const model=`import hashlib,json,sys
DAY=86400000
out=[]
for case in json.load(sys.stdin):
    ok=[r for r in case["receipts"] if r["triple"]==case["triple"] and r["smoke"]["help"] and r["smoke"]["toolDispatch"] and case["now"]-r["publishedAtMs"]<=7*DAY and r["contracts"]==case["contracts"]]
    ok.sort(key=lambda r:(r["publishedAtMs"],r["binary"]["sha256"]),reverse=True)
    order=[]
    for r in ok:
        identity=hashlib.sha256(json.dumps([[r[k]["name"],r[k]["sha256"],r[k]["bytes"]] for k in ("binary","release")],separators=(",",":")).encode()).hexdigest()
        if identity not in order: order.append(identity)
    if not order: out.append({"action":"build","order":[]})
    else: out.append({"action":"current" if case.get("installed")==ok[0]["binary"]["sha256"] else "adopt","order":order})
print(json.dumps(out))`;
 const run=spawnSync(python,["-I","-c",model],{input:JSON.stringify(rows.map(row=>({receipts:row.receipts,triple,now,contracts:{a:hex(9)},installed:row.installed}))),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {action:string;order:string[]}[];
 for(const [index,row] of rows.entries()){
  const verified=await greenVerifiedV1(async()=>true,row.receipts);
  const decision=greenSelectV1({receipts:row.receipts,triple,nowMs:now,verified,need:{contracts:{a:hex(9)}},...row.installed===undefined?{}:{installedBinary:row.installed}});
  expect({action:decision.action,order:decision.order},row.name).toEqual((expected[index]) as never);
 }
});

test("a stale installed binary is never selected again",async()=>{
 const rows=[receipt(1),receipt(2)],decision=greenSelectV1({receipts:rows,verified:await greenVerifiedV1(async()=>true,rows),triple,nowMs:11*DAY,installedBinary:hex(102),installedStale:true});
 expect(decision.order).not.toContain(hex(102));
 expect(decision.action).toBe("build");
});

test("the triple names the machine the way Rust does and refuses what the fleet does not build for",()=>{
 expect(greenTripleV1({platform:"darwin",arch:"arm64"} as never)).toBeDefined();
 expect(greenTripleV1({platform:"freebsd",arch:"x64"} as never)).toBeUndefined();
});

test("receipts are read from the store only when well-formed and of the asked triple",()=>{
 const store=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"green-"));roots.push(store);
 const directory=join(store,...GREEN_GENERATION_POLICY_V1.directory,triple),good=receipt(5);
 mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,good.generation+".json"),JSON.stringify(good));
 writeFileSync(join(directory,"broken.json"),"{");
 writeFileSync(join(directory,"other.json"),JSON.stringify({...good,extra:1}));
 expect(greenReceiptsV1(store,triple).map(row=>row.generation)).toEqual([good.generation]);
 expect(greenReceiptsV1(store,"x86_64-unknown-linux-gnu")).toEqual([]);
 expect(greenReceiptsV1(undefined,triple)).toEqual([]);
});

test("the contracts digest every contract file of the checkout and refuse when one is missing",()=>{
 const contracts=greenContractsV1(repoRoot);
 expect(contracts).toBeDefined();
 for(const digest of Object.values(contracts!))expect(digest).toMatch(/^[a-f0-9]{64}$/u);
 const empty=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"green-"));roots.push(empty);
 expect(greenContractsV1(empty)).toBeUndefined();
 expect(greenContractDigestV1("facts","not json")).toBeUndefined();
});

test("the vectors decide equally in TypeScript and in the independent Python model, including digest match, digest mismatch and a bad signature",async()=>{
 const dir=fileURLToPath(new URL("./",import.meta.url)),cases=(JSON.parse(readFileSync(join(dir,"🔣️.json"),"utf8")) as {cases:Record<string,any>[]}).cases;
 const run=spawnSync(python,["-I",join(dir,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {action:string;order:string[];reason?:string}[];
 for(const [index,row] of cases.entries()){
  const receipts=(row.rows as Record<string,any>[]).map((r,at)=>receipt(1,{triple:r.triple,sourceClosure:r.source,binary:{name:"repo",sha256:r.binary,bytes:1},release:{name:"r",sha256:hex(at+201),bytes:1},...r.dispatcher?{
   dispatcher:{name:"repo-dispatch",sha256:r.dispatcher,bytes:1},release:{name:"release-source.json",sha256:r.release,bytes:1},
  }:{},publishedAtMs:r.at,smoke:{help:r.help,toolDispatch:r.tool},contracts:digests(r.contracts),publisher:"o",signature:{origin:"o",value:`s${at}`}}));
  const verified=await greenVerifiedV1(async(_origin,_text,signature)=>row.rows[Number(signature.slice(1))].valid!==false,receipts);
  const decision=greenSelectV1({receipts,triple:row.triple,nowMs:row.nowMs,verified:row.set==="copy"?new Set(verified):verified,...row.installed===undefined?{}:{installedBinary:row.installed},...row.installedRelease===undefined?{}:{installedRelease:row.installedRelease},...row.adopted===undefined?{}:{installedAdoption:{binary:row.adopted,release:row.adoptedRelease}},...row.installedStale===true?{installedStale:true}:{},...row.need===undefined?{}:{need:{...row.need.contracts===undefined?{}:{contracts:digests(row.need.contracts)},...row.need.sourceClosure===undefined?{}:{sourceClosure:row.need.sourceClosure},...row.need.notBeforeMs===undefined?{}:{notBeforeMs:row.need.notBeforeMs},...row.need.accepts===undefined?{}:{accepts:Object.fromEntries(Object.entries(row.need.accepts as Record<string,string[]>).map(([path,rows])=>[path,rows.map(item=>digest(item))]))}}}});
  expect({action:decision.action,order:decision.order,...decision.reason===undefined?{}:{reason:decision.reason}},row.name).toEqual(expected[index] as never);
 }
 expect(cases.some(row=>row.name.includes("signature")),"vectors name the signature").toBe(true);
});

test("a receipt is signed with the fleet identity of the machine and verified only against a registered origin and its exact text",async()=>{
 const body=receipt(5) as Omit<GreenReceiptV1,"signature"> as never as GreenReceiptV1,{signature:_s,...bare}=body;
 expect(greenReceiptTextV1(bare)).toBe(greenReceiptTextV1({...bare}));
 const scratch=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"green-nokey-"));
 roots.push(scratch);
 expect(greenSignV1(scratch,bare)).toBeUndefined();
 const good={...bare,signature:{origin:"g1-m01",value:"x"}} as GreenReceiptV1;
 const verifier=async(origin:string,text:string,value:string)=>origin==="g1-m01"&&value==="ok:"+createHash("sha256").update(text).digest("hex");
 const signed={...bare,signature:{origin:"g1-m01",value:"ok:"+createHash("sha256").update(greenReceiptTextV1(bare)).digest("hex")}} as GreenReceiptV1,tampered={...signed,generation:hex(77)} as GreenReceiptV1,stranger={...signed,signature:{origin:"g1-m99",value:signed.signature.value}} as GreenReceiptV1;
 const set=await greenVerifiedV1(verifier,[signed,tampered,stranger,good as never]);
 expect(set.size).toBe(1);
 expect(greenReceiptVerifiedV1(signed,set)).toBe(true);
 expect(greenReceiptVerifiedV1(tampered,set)).toBe(false);
 expect(greenReceiptVerifiedV1(stranger,set)).toBe(false);
 const decision=greenSelectV1({receipts:[tampered,stranger,signed],verified:set,triple,nowMs:11*DAY});
 expect(decision.order).toEqual([greenPayloadIdentityV1(signed)]);
});
