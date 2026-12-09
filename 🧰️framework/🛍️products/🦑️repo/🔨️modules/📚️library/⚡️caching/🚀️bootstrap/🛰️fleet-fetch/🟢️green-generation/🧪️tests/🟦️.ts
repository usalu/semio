import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetFetchContextV1} from "../../🟦️.ts";
import {GREEN_GENERATION_POLICY_V1 as P,greenPayloadPresentV1,greenPublishV1,greenReceiptOfBuildV1,greenReceiptsV1,greenReceiptValidV1,greenSelectV1,greenTextV1,greenTripleV1,type GreenReceiptV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 🟢️ Contract: the fleet installs the newest green generation of its host class; a receipt that failed its smoke, is too old, is before the floor or belongs to another class never counts; the rule equals an independent Python oracle on the JSON vectors.
 * @see ../🟦️.ts */
type Row=(typeof fixture.cases)[number]["rows"][number];
const expand=(row:Row):GreenReceiptV1=>({version:1,triple:row.triple,kind:"native-repo",name:"repo-release",sourceClosure:row.source,identity:"toolchain-1",toolchain:"c".repeat(64),generation:"d".repeat(64),binary:{name:"repo",sha256:row.binary,bytes:68038048},release:{name:"release-source.json",sha256:"e".repeat(64),bytes:762},smoke:{help:row.help,toolDispatch:row.tool},contracts:row.contracts,publishedAtMs:row.at,publisher:"g1-server"});
const oracle=(payload:unknown)=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"decide",JSON.stringify(payload)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};

test("the selection equals the oracle on every vector",()=>{
 const expected=oracle(fixture.cases);
 fixture.cases.forEach((row,index)=>{
  const decision=greenSelectV1({receipts:row.rows.map(expand),triple:row.triple,nowMs:row.nowMs,...(row as {installed?:string}).installed===undefined?{}:{installedBinary:(row as {installed?:string}).installed},...(row as {installedStale?:boolean}).installedStale===true?{installedStale:true}:{},...(row as {need?:object}).need===undefined?{}:{need:(row as {need?:object}).need}});
  expect(decision,row.name).toEqual(expected[index]);
 });
});

test("the policy of the vectors is the policy of the oracle",()=>{
 expect(P.maximumAgeMilliseconds).toBe(Number(/MAXIMUM_AGE=(\d+)/u.exec(readFileSync(join(import.meta.dir,"🐍️.py"),"utf8"))![1]));
});

const scratch=(label:string)=>mkdtempSync(join(tmpdir(),`green-${label}-`));
const receipt=(over:Partial<GreenReceiptV1>={}):GreenReceiptV1=>({...expand({...fixture.cases[2]!.rows[1],contracts:{cargo:"a".repeat(64)}} as Row),triple:"darwin-arm64",publishedAtMs:Date.now(),...over});

test("a receipt of the schema is valid and a malformed one is not",()=>{
 expect(greenReceiptValidV1(receipt())).toBe(true);
 expect(greenReceiptValidV1({...receipt(),sourceClosure:"nope"})).toBe(false);
 expect(greenReceiptValidV1({...receipt(),extra:1})).toBe(false);
 expect(greenReceiptValidV1({...receipt(),triple:"Darwin ARM"})).toBe(false);
});

test("the host class is the class of every other built artifact",()=>{
 expect(greenTripleV1({platform:"darwin",arch:"arm64"})).toBe("darwin-arm64");
 expect(greenTripleV1({platform:"linux",arch:"x64",libc:"gnu"})).toBe("linux-x64-gnu");
 expect(greenTripleV1({platform:"plan9",arch:"x64"})).toBeUndefined();
});

const listing=(path:string)=>{try{return readdirSync(path).filter(name=>!name.startsWith("."));}catch{return [] as string[];}};

test("a receipt is published only with its payload record, read back, and the oldest beyond the keep are removed",async()=>{
 const store=scratch("store"),root=scratch("root"),context=fleetFetchContextV1({},root,{storeRoot:store,remote:undefined}),host={platform:"darwin",arch:"arm64"},directory=join(store,...P.directory,"darwin-arm64");
 try{
  expect((await greenPublishV1(context,receipt(),host)).reason).toBe("the payload record is not in the fleet store");
  expect(await greenPayloadPresentV1(context,receipt(),host)).toBe(false);
  expect((await greenPublishV1(context,receipt({smoke:{help:true,toolDispatch:false}}),host,async()=>true)).published).toBe(false);
  expect((await greenPublishV1(context,{...receipt(),version:2} as never,host,async()=>true)).published).toBe(false);
  expect(listing(directory)).toEqual([]);
  for(let at=1;at<=P.keepReceipts+3;at++)expect((await greenPublishV1(context,receipt({publishedAtMs:at,binary:{name:"repo",sha256:at.toString(16).padStart(64,"0"),bytes:9}}),host,async()=>true)).published).toBe(true);
  expect(listing(directory).length).toBe(P.keepReceipts);
  expect(greenReceiptsV1(store,"darwin-arm64")[0]!.publishedAtMs).toBe(P.keepReceipts+3);
  expect(greenReceiptsV1(store,"darwin-arm64").at(-1)!.publishedAtMs).toBe(4);
  expect(greenReceiptsV1(store,"darwin-arm64").map(row=>row.publishedAtMs)).toEqual([...greenReceiptsV1(store,"darwin-arm64")].map(row=>row.publishedAtMs).sort((left,right)=>right-left));
 }finally{rmSync(store,{recursive:true,force:true});rmSync(root,{recursive:true,force:true});}
});

test("receipts are read newest first and a corrupt or foreign file is skipped",()=>{
 const store=scratch("read"),directory=join(store,...P.directory,"darwin-arm64");
 try{
  rmSync(directory,{recursive:true,force:true});
  const write=(name:string,text:string)=>{mkdirSync(directory,{recursive:true});writeFileSync(join(directory,name),text);};
  write("000000000000001-aaaa.json",JSON.stringify(receipt({publishedAtMs:1})));
  write("000000000000002-bbbb.json",JSON.stringify(receipt({publishedAtMs:2})));
  write("000000000000003-cccc.json","{not json");
  write("000000000000004-dddd.json",JSON.stringify({...receipt({publishedAtMs:4}),triple:"linux-x64-gnu"}));
  write("000000000000005-eeee.json",JSON.stringify({...receipt(),version:2}));
  expect(greenReceiptsV1(store,"darwin-arm64").map(row=>row.publishedAtMs)).toEqual([2,1]);
  expect(greenReceiptsV1(undefined,"darwin-arm64")).toEqual([]);
  expect(greenReceiptsV1(store,"win32-x64")).toEqual([]);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("the receipt of a build binds the manifest, the release receipt and the smoke, and refuses a build that lacks a toolchain",()=>{
 const manifest={version:1 as const,kind:"native-repo" as const,name:"repo-release",sourceClosure:"a".repeat(64),identity:"toolchain-1",artifacts:[{path:"repo",sha256:"b".repeat(64),bytes:10},{path:"release-source.json",sha256:"c".repeat(64),bytes:5}]};
 const base={manifest,contracts:{cargo:"a".repeat(64)},generation:"d".repeat(64),triple:"darwin-arm64",publisher:"g1-m01",nowMs:7,smoke:{help:true,toolDispatch:true}};
 const row=greenReceiptOfBuildV1({...base,releaseReceipt:{toolchainIdentity:"f".repeat(64)}});
 expect(row?.sourceClosure).toBe("a".repeat(64));expect(row?.toolchain).toBe("f".repeat(64));expect(row?.binary.sha256).toBe("b".repeat(64));expect(row?.release.sha256).toBe("c".repeat(64));
 expect(greenReceiptOfBuildV1({...base,releaseReceipt:{}})).toBeUndefined();
});

test("every text is told in both languages",()=>{
 for(const key of ["published","notPublished","adopted","current","build","rejected"] as const){
  const values={generation:"g",triple:"t",closure:"c",reason:"r"};
  expect(greenTextV1(key,values,{})).toContain(" / ");
  expect(greenTextV1(key,values,{SEMIO_LANGUAGE:"de"})).not.toContain("{");
  expect(greenTextV1(key,values,{SEMIO_LANGUAGE:"en"})).not.toContain(" / ");
 }
});
