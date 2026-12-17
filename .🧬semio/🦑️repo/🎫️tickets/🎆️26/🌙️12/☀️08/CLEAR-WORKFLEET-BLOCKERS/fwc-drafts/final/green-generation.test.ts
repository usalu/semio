/** 🟢️ Contract: the choice of a green generation follows the schema (receipts of the host class that passed their smoke, within the age and the floor, built under the needed contracts, newest first), receipts are read from the group store only when well-formed, and the contract digests are stable. The selection equals an independent Python model.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1,greenReceiptValidV1,greenReceiptsV1,greenSelectV1,greenTripleV1,greenVerifiedV1,greenReceiptVerifiedV1,type GreenReceiptV1} from "../🟦️.ts";
import {greenContractDigestV1,greenContractsV1} from "../📜️contracts/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",roots:string[]=[],repoRoot=fileURLToPath(import.meta.url).split("/🧰️framework/")[0]!,triple="aarch64-apple-darwin",DAY=86400000;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

const hex=(seed:number)=>(seed.toString(16).padStart(2,"0")).repeat(32);
const receipt=(seed:number,over:Partial<GreenReceiptV1>={}):GreenReceiptV1=>({version:1,triple,kind:"native-repo",name:"repo-release",sourceClosure:hex(1),identity:"id",toolchain:"tc",generation:hex(seed),binary:{name:"repo",sha256:hex(seed+100),bytes:1},release:{name:"r",sha256:hex(seed+200),bytes:1},smoke:{help:true,toolDispatch:true},contracts:{a:hex(9)},publishedAtMs:10*DAY+seed,publisher:"p",signature:{origin:"p",value:"good"+seed},...over});
const verifier=async(origin:string,_text:string,value:string)=>origin==="p"&&value.startsWith("good");

test("a receipt validates against the schema and a malformed one does not",()=>{
 const ajv=new Ajv({strict:false}),{$id:_id,...body}=schema as Record<string,unknown>,validate=ajv.compile({...body,$ref:"#/definitions/Receipt"}),good=receipt(3);
 expect(validate(good),JSON.stringify(validate.errors)).toBe(true);
 expect(greenReceiptValidV1(good)).toBe(true);
 expect(validate({...good,extra:1})).toBe(false);
 expect(validate({...good,triple:"x"})).toBe(false);
 expect(greenReceiptValidV1({...good,generation:"zz"})).toBe(false);
 expect(greenReceiptValidV1((({signature:_s,...rest})=>rest)(good))).toBe(false);
 expect(validate({...good,dispatcher:{name:"repo-dispatch",sha256:hex(7),bytes:3}}),JSON.stringify(validate.errors)).toBe(true);
});

test("the selection equals the independent Python model on every vector, signatures included",async()=>{
 const cases=vectors.cases as readonly Record<string,any>[];
 const run=spawnSync(python,["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {action:string;order:string[];reason?:string}[];
 expect(expected.length).toBe(cases.length);
 for(const [index,row] of cases.entries()){
  const contracts=(value:Record<string,string>)=>Object.fromEntries(Object.entries(value).map(([key,digest])=>[key,createHash("sha256").update(digest).digest("hex")]));
  const receipts=row.rows.map((entry:Record<string,any>,at:number)=>receipt(at+1,{triple:entry.triple,sourceClosure:entry.source,binary:{name:"repo",sha256:entry.binary,bytes:1},smoke:{help:entry.help,toolDispatch:entry.tool},contracts:contracts(entry.contracts),publishedAtMs:entry.at,signature:{origin:"p",value:(entry.valid===false?"bad":"good")+at}})) as GreenReceiptV1[];
  const minted=await greenVerifiedV1(verifier,receipts),verified=row.set==="copy"?new Set(minted):minted;
  const decision=greenSelectV1({receipts,verified,triple:row.triple,nowMs:row.nowMs,...row.need===undefined?{}:{need:{...row.need,...row.need.contracts===undefined?{}:{contracts:contracts(row.need.contracts)}}},...row.installed===undefined?{}:{installedBinary:row.installed},...row.installedStale===true?{installedStale:true}:{}});
  expect({action:decision.action,order:decision.order,...decision.reason===undefined?{}:{reason:decision.reason}},row.name).toEqual(expected[index]!);
 }
});

test("a receipt counts only when it is in a set that greenVerifiedV1 returned, byte for byte and signed by its publisher",async()=>{
 const good=receipt(1),other=receipt(2,{publisher:"q"}),verified=await greenVerifiedV1(verifier,[good,other]);
 expect(greenReceiptVerifiedV1(good,verified)).toBe(true);
 expect(greenReceiptVerifiedV1(other,verified),"signed by p, published as q").toBe(false);
 expect(greenReceiptVerifiedV1({...good,generation:hex(77)},verified),"any changed field").toBe(false);
 expect(greenReceiptVerifiedV1(good,new Set(verified)),"a copy").toBe(false);
 expect(greenReceiptVerifiedV1(good,new Set()),"an empty hand-made set").toBe(false);
 expect(greenSelectV1({receipts:[good],verified:new Set(),triple,nowMs:11*DAY}).reason).toBe("badSignature");
});

test("a stale installed binary is never selected again",async()=>{
 const rows=[receipt(1),receipt(2)],decision=greenSelectV1({receipts:rows,verified:await greenVerifiedV1(verifier,rows),triple,nowMs:11*DAY,installedBinary:hex(102),installedStale:true});
 expect(decision.order).not.toContain(hex(102));
 expect(decision.action).toBe("build");
});

test("the triple names the machine the way Rust does and refuses what the fleet does not build for",()=>{
 expect(greenTripleV1({platform:"darwin",arch:"arm64"} as never)).toBeDefined();
 expect(greenTripleV1({platform:"freebsd",arch:"x64"} as never)).toBeUndefined();
});

test("receipts are read from the store only when well-formed and of the asked triple",()=>{
 const store=mkdtempSync(join(tmpdir(),"green-"));roots.push(store);
 const directory=join(store,...GREEN_GENERATION_POLICY_V1.directory,triple),good=receipt(5);
 mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,good.generation+".json"),JSON.stringify(good));
 writeFileSync(join(directory,"broken.json"),"{");
 writeFileSync(join(directory,"other.json"),JSON.stringify({...good,extra:1}));
 writeFileSync(join(directory,"unsigned.json"),JSON.stringify((({signature:_s,...rest})=>rest)(receipt(6))));
 expect(greenReceiptsV1(store,triple).map(row=>row.generation)).toEqual([good.generation]);
 expect(greenReceiptsV1(store,"x86_64-unknown-linux-gnu")).toEqual([]);
 expect(greenReceiptsV1(undefined,triple)).toEqual([]);
});

test("the contracts digest every contract file of the checkout and refuse when one is missing",()=>{
 const contracts=greenContractsV1(repoRoot);
 expect(contracts).toBeDefined();
 for(const digest of Object.values(contracts!))expect(digest).toMatch(/^[a-f0-9]{64}$/u);
 const empty=mkdtempSync(join(tmpdir(),"green-"));roots.push(empty);
 expect(greenContractsV1(empty)).toBeUndefined();
 expect(greenContractDigestV1("facts","not json")).toBeUndefined();
});
