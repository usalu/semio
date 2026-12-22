/** 🚫️ Contract: every receipt the selection leaves out has exactly one typed exclusion, the first predicate it fails in the declared order, with the contract files that differ for `incompatible`; unrecognized waivers and alternate digests cannot hide a refusal; the exclusion text is bilingual. The exclusions equal an independent Python model.
 * @see ../../🟦️.ts `greenExclusionsV1` @see ./🐍️.py */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {GREEN_PREDICATES_V1,greenExclusionTextV1,greenExclusionsV1,greenReceiptVerifiedV1,greenSelectV1,greenVerifiedV1,type GreenReceiptV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",triple="aarch64-apple-darwin",DAY=86400000,now=40*DAY,hex=(seed:number)=>seed.toString(16).padStart(2,"0").repeat(32);
const receipt=(seed:number,over:Partial<GreenReceiptV1>={}):GreenReceiptV1=>({version:1,triple,kind:"native-repo",name:"repo-release",sourceClosure:hex(1),identity:"id",toolchain:"tc",generation:hex(seed),binary:{name:"repo",sha256:hex(seed+100),bytes:1},release:{name:"r",sha256:hex(seed+200),bytes:1},smoke:{help:true,toolDispatch:true},contracts:{a:hex(9),b:hex(8)},publishedAtMs:now-DAY+seed,publisher:"g1-m01",signature:{origin:"g1-m01",value:`sig-${seed}`},...over});
const need={contracts:{a:hex(9),b:hex(8)}};
const rows=[receipt(1,{contracts:{a:hex(7),b:hex(7)}}),receipt(2,{triple:"x86_64-unknown-linux-gnu"}),receipt(3,{smoke:{help:true,toolDispatch:false}}),receipt(4,{signature:{origin:"g1-m01",value:"forged"}}),receipt(5,{publishedAtMs:now-30*DAY}),receipt(6),receipt(7,{contracts:{a:hex(9),b:hex(7)}})];
const verified=await greenVerifiedV1(async(_origin,_text,signature)=>signature!=="forged",rows),valid=(row:GreenReceiptV1)=>greenReceiptVerifiedV1(row,verified);

test("every excluded receipt names the first predicate it fails and the contract files that differ",()=>{
 const found=greenExclusionsV1({receipts:rows,verified,triple,nowMs:now,need});
 expect(found.map(row=>[row.binary,row.predicate,row.paths])).toEqual([[hex(107),"incompatible",["b"]],[hex(104),"badSignature",[]],[hex(103),"notGreen",[]],[hex(102),"none",[]],[hex(101),"incompatible",["a","b"]],[hex(105),"tooOld",[]]]);
 expect(found.some(row=>row.binary===hex(106))).toBe(false);
 expect(greenSelectV1({receipts:rows,verified,triple,nowMs:now,need}).order.length).toBe(1);
});

test("unrecognized waiver and accepted digests cannot hide a strict contract refusal",()=>{
 const only=[rows[0]!,rows[6]!];
 const extended={receipts:only,verified,triple,nowMs:now,need:{...need,accepts:{a:[hex(7)],b:[hex(7)]}},waive:["incompatible"] as never};
 expect(greenSelectV1(extended).reason).toBe("incompatible");
 expect(greenExclusionsV1(extended).map(row=>[row.predicate,row.paths])).toEqual([["incompatible",["b"]],["incompatible",["a","b"]]]);
});

test("witnessed compatibility and a refused incompatible waiver agree with SQLite",async()=>{
 const cases=await Bun.file(new URL("./compatibility.json",import.meta.url)).json() as {name:string;digest:number;accepted:boolean;waive:string|null;old:boolean;eligible:boolean}[],db=new Database(":memory:");
 try{for(const scenario of cases){const candidate=receipt(1,{contracts:{a:hex(scenario.digest),b:hex(8)},publishedAtMs:scenario.old?now-30*DAY:now-DAY}),verified=await greenVerifiedV1(async()=>true,[candidate]),input={receipts:[candidate],verified,triple,nowMs:now,need:{...need,...scenario.accepted?{accepts:{a:[hex(scenario.digest)]}}:{}},...scenario.waive===null?{}:{waive:[scenario.waive as (typeof GREEN_PREDICATES_V1)[number]]}},oracle=db.query("SELECT ((?1 = 9) OR (?2 AND ?3 <> \"incompatible\")) AND (NOT ?4 OR ?3 = \"tooOld\") AS eligible").get(scenario.digest,Number(scenario.accepted),scenario.waive??"",Number(scenario.old)) as {eligible:number};expect(Boolean(oracle.eligible),scenario.name).toBe(scenario.eligible);expect(greenSelectV1(input).action!=="build",scenario.name).toBe(scenario.eligible);expect(greenExclusionsV1(input).length===0,scenario.name).toBe(scenario.eligible);}}finally{db.close();}
});

test("the exclusion text names generation, publisher and predicate in both languages and every predicate has a text",async()=>{
 const [row]=greenExclusionsV1({receipts:[receipt(1,{contracts:{a:hex(7),b:hex(8)}})],verified:await greenVerifiedV1(async()=>true,[receipt(1,{contracts:{a:hex(7),b:hex(8)}})]),triple,nowMs:now,need});
 expect(greenExclusionTextV1(row!,{SEMIO_LANGUAGE:"en"})).toContain("excluded by predicate incompatible (1 contract file(s) differ)");
 expect(greenExclusionTextV1(row!,{SEMIO_LANGUAGE:"de"})).toContain("durch Prädikat incompatible ausgeschlossen (1 Vertragsdatei(en) weichen ab)");
 expect(greenExclusionTextV1(row!,{})).toContain(" / ");
 for(const name of GREEN_PREDICATES_V1){expect(schema.definitions.Predicates.const[name].en.length).toBeGreaterThan(0);expect(schema.definitions.Predicates.const[name].de.length).toBeGreaterThan(0);}
});

test("the exclusions equal an independent Python model",()=>{
 const cases=[{waive:[]},{waive:["incompatible"]},{waive:[],installed:hex(106),installedStale:true}].map(extra=>({triple,nowMs:now,need,...extra,rows:rows.map(row=>({triple:row.triple,help:row.smoke.help,tool:row.smoke.toolDispatch,valid:valid(row),at:row.publishedAtMs,contracts:row.contracts,binary:row.binary.sha256}))}));
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 if(run.status!==0)return;
 const theirs=JSON.parse(run.stdout) as [string,string,string[]][][];
 cases.forEach((row,index)=>{
  const ours=greenExclusionsV1({receipts:rows,verified,triple,nowMs:now,need,waive:row.waive as never,...row.installed===undefined?{}:{installedBinary:row.installed,installedStale:true}}).map(item=>[item.binary,item.predicate,[...item.paths]]);
  expect(ours,JSON.stringify(row.waive)+String(index)).toEqual(theirs[index]!);
 });
});
