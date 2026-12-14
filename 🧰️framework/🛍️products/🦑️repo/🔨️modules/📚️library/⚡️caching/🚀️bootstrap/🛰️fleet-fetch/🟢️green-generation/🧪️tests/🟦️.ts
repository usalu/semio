/** 🟢️ Contract: the choice of a green generation follows the schema (receipts of the host class that passed their smoke, within the age and the floor, built under the needed contracts, newest first), receipts are read from the group store only when well-formed, and the contract digests are stable. The selection equals an independent Python model.
 * @see ../🧬️schema/🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1,greenReceiptValidV1,greenReceiptsV1,greenSelectV1,greenTripleV1,type GreenReceiptV1} from "../🟦️.ts";
import {greenContractDigestV1,greenContractsV1} from "../📜️contracts/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",roots:string[]=[],repoRoot=fileURLToPath(import.meta.url).split("/🧰️framework/")[0]!,triple="aarch64-apple-darwin",DAY=86400000;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

const hex=(seed:number)=>(seed.toString(16).padStart(2,"0")).repeat(32);
const receipt=(seed:number,over:Partial<GreenReceiptV1>={}):GreenReceiptV1=>({version:1,triple,kind:"native-repo",name:"repo-release",sourceClosure:hex(1),identity:"id",toolchain:"tc",generation:hex(seed),binary:{name:"repo",sha256:hex(seed+100),bytes:1},release:{name:"r",sha256:hex(seed+200),bytes:1},smoke:{help:true,toolDispatch:true},contracts:{a:hex(9)},publishedAtMs:10*DAY+seed,publisher:"p",...over});

test("a receipt validates against the schema and a malformed one does not",()=>{
 const ajv=new Ajv({strict:false}),{$id:_id,...body}=schema as Record<string,unknown>,validate=ajv.compile({...body,$ref:"#/definitions/Receipt"}),good=receipt(3);
 expect(validate(good),JSON.stringify(validate.errors)).toBe(true);
 expect(greenReceiptValidV1(good)).toBe(true);
 expect(validate({...good,extra:1})).toBe(false);
 expect(validate({...good,triple:"x"})).toBe(false);
 expect(greenReceiptValidV1({...good,generation:"zz"})).toBe(false);
});

test("the selection equals an independent Python model on a table of situations",()=>{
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
 const model=`import json,sys
DAY=86400000
out=[]
for case in json.load(sys.stdin):
    ok=[r for r in case["receipts"] if r["triple"]==case["triple"] and r["smoke"]["help"] and r["smoke"]["toolDispatch"] and case["now"]-r["publishedAtMs"]<=7*DAY and r["contracts"]==case["contracts"]]
    ok.sort(key=lambda r:(r["publishedAtMs"],r["binary"]["sha256"]),reverse=True)
    order=[]
    for r in ok:
        if r["binary"]["sha256"] not in order: order.append(r["binary"]["sha256"])
    if not order: out.append({"action":"build","order":[]})
    else: out.append({"action":"current" if case.get("installed")==order[0] else "adopt","order":order})
print(json.dumps(out))`;
 const run=spawnSync(python,["-I","-c",model],{input:JSON.stringify(rows.map(row=>({receipts:row.receipts,triple,now,contracts:{a:hex(9)},installed:row.installed}))),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {action:string;order:string[]}[];
 rows.forEach((row,index)=>{
  const decision=greenSelectV1({receipts:row.receipts,triple,nowMs:now,need:{contracts:{a:hex(9)}},...row.installed===undefined?{}:{installedBinary:row.installed}});
  expect({action:decision.action,order:decision.order},row.name).toEqual((expected[index]) as never);
 });
});

test("a stale installed binary is never selected again",()=>{
 const rows=[receipt(1),receipt(2)],decision=greenSelectV1({receipts:rows,triple,nowMs:11*DAY,installedBinary:hex(102),installedStale:true});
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
