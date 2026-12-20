import {afterAll,expect,test} from "bun:test";
import {createPublicKey,generateKeyPairSync,randomBytes,sign} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createFleetRegistryV1,createFleetVerifierV1,loadFleetSignerV1,syncFleetIdentityV1} from "../../🟦️.ts";
import {createFleetInlineSignatureCheckerV1,createFleetSignaturePoolV1,fleetSignatureWorkersOfMachineV1,FLEET_SIGNATURE_POOL_POLICY_V1,type FleetSignatureCheckerV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

type CaseV1={name:string;publicKey:string;message:string;signature:string;expected:boolean};
const scratch:string[]=[],pools:FleetSignatureCheckerV1[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`signature-pool-${label}-`));scratch.push(path);return path;};
afterAll(async()=>{for(const pool of pools)await pool.close();for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const keyOf=(encoded:string)=>createPublicKey({key:Buffer.from(encoded,"base64url"),format:"der",type:"spki"});
const started=async(workers:number,extra:Parameters<typeof createFleetSignaturePoolV1>[0]={})=>{
 const pool=createFleetSignaturePoolV1({workers,...extra});pools.push(pool);
 const until=Date.now()+20000;while(pool.stats().workers<workers&&Date.now()<until)await new Promise(done=>setTimeout(done,10));
 expect(pool.stats().workers,"the workers started").toBe(workers);return pool;
};
const oracle=(rows:readonly CaseV1[]):boolean[]=>{
 const folder=directory("oracle"),file=join(folder,"cases.json");writeFileSync(file,JSON.stringify({cases:rows}));
 const answer=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),file]);expect(answer.stderr.toString()).toBe("");
 return JSON.parse(answer.stdout.toString()) as boolean[];
};

/** 🧵️ Contract: the verdict of a signature is the same inline, on a worker thread and in the independent RFC 8032 model of `🐍️.py`, on the vectors and on mutations of them.
 * @see ../🟦️.ts */
test("the pool and the inline check answer every vector as the vectors say, and the independent model agrees",async()=>{
 const rows=cases.cases as CaseV1[],pool=await started(2),inline=createFleetInlineSignatureCheckerV1(),model=oracle(rows);
 for(const [index,row] of rows.entries()){
  const key=keyOf(row.publicKey);
  expect({name:row.name,pool:await pool.check(key,row.message,row.signature)}).toEqual({name:row.name,pool:row.expected});
  expect({name:row.name,inline:await inline.check(key,row.message,row.signature)}).toEqual({name:row.name,inline:row.expected});
  expect({name:row.name,model:model[index]}).toEqual({name:row.name,model:row.expected});
 }
},{timeout:60000});

test("the pool equals the independent model on 240 seeded mutations of signed requests",async()=>{
 let seed=20261219;const next=()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
 const pairs=Array.from({length:3},()=>generateKeyPairSync("ed25519")),rows:CaseV1[]=[],keys=new Map<string,string>();
 for(let index=0;index<240;index++){
  const pair=pairs[Math.floor(next()*pairs.length)]!,other=pairs[Math.floor(next()*pairs.length)]!,message="semio-fleet-v1\ncache\ng1-m"+index+"\ncache-read\n"+Math.floor(next()*1e12)+"\n"+randomBytes(16).toString("base64url")+"\nHEAD\n/semio/cas/"+randomBytes(32).toString("hex")+"\n-";
  const signature=Buffer.from(sign(null,Buffer.from(message),pair.privateKey)),mode=Math.floor(next()*5);
  if(mode===1)signature[Math.floor(next()*64)]^=1<<Math.floor(next()*8);
  const publicKey=(mode===2?other:pair).publicKey.export({type:"spki",format:"der"}).toString("base64url");
  rows.push({name:"mutation "+index+" mode "+mode,publicKey,message:mode===3?message+"x":message,signature:(mode===4?signature.subarray(0,63+Math.floor(next()*2)):signature).toString("base64url"),expected:false});keys.set(publicKey,publicKey);
 }
 const model=oracle(rows),pool=await started(3),got=await Promise.all(rows.map(row=>pool.check(keyOf(row.publicKey),row.message,row.signature)));
 for(const [index,row] of rows.entries())expect({name:row.name,got:got[index]}).toEqual({name:row.name,got:model[index]});
 expect(model.filter(Boolean).length,"unmutated cases verify, mutated do not").toBeGreaterThan(20);
 expect(model.filter(value=>!value).length).toBeGreaterThan(100);
},{timeout:60000});

test("a burst is verified in batches on the workers, every verdict reaches its caller, and an idle pool takes one item at once",async()=>{
 const pair=generateKeyPairSync("ed25519"),pool=await started(2);
 const make=(index:number)=>{const message="m"+index,good=index%7!==0,signature=sign(null,Buffer.from(good?message:"other"+index),pair.privateKey).toString("base64url");return {message,signature,good};};
 const lone=make(1);expect(await pool.check(pair.publicKey,lone.message,lone.signature)).toBe(true);expect(pool.stats().largestBatch).toBe(1);
 const rows=Array.from({length:3000},(_,index)=>make(index)),got=await Promise.all(rows.map(row=>pool.check(pair.publicKey,row.message,row.signature)));
 expect(got).toEqual(rows.map(row=>row.good));
 const stats=pool.stats();
 expect(stats.items+stats.inline).toBe(3001);
 expect(stats.largestBatch,"a busy worker takes the queue in batches").toBeGreaterThan(1);
 expect(stats.largestBatch).toBeLessThanOrEqual(FLEET_SIGNATURE_POOL_POLICY_V1.batchLimit);
 expect(stats.batches).toBeLessThan(stats.items);
},{timeout:60000});

test("a queue beyond maximumPending is checked on the calling thread with the same verdicts, and a closed pool or none at all checks inline",async()=>{
 const pair=generateKeyPairSync("ed25519"),pool=await started(1,{maximumPending:4,batchLimit:2}),text=(index:number)=>"t"+index,sig=(index:number)=>sign(null,Buffer.from(text(index)),pair.privateKey).toString("base64url");
 const got=await Promise.all(Array.from({length:200},(_,index)=>pool.check(pair.publicKey,index%2===0?text(index):"x",sig(index))));
 expect(got).toEqual(Array.from({length:200},(_,index)=>index%2===0));expect(pool.stats().inline,"the overflow was checked inline").toBeGreaterThan(0);
 const waiting=Promise.all(Array.from({length:20},(_,index)=>pool.check(pair.publicKey,text(index),sig(index))));await pool.close();
 expect(await waiting).toEqual(Array(20).fill(true));
 expect(await pool.check(pair.publicKey,text(1),sig(1)),"after close").toBe(true);
 const none=createFleetSignaturePoolV1({workers:0});expect(none.stats().workers).toBe(0);expect(await none.check(pair.publicKey,"a",sig(1))).toBe(false);
},{timeout:60000});

test("a pool answers inline while its workers start, so the first requests never wait for a thread",async()=>{
 const pair=generateKeyPairSync("ed25519"),pool=createFleetSignaturePoolV1({workers:2});pools.push(pool);
 const signature=sign(null,Buffer.from("first"),pair.privateKey).toString("base64url");
 expect(await pool.check(pair.publicKey,"first",signature)).toBe(true);expect(await pool.check(pair.publicKey,"second",signature)).toBe(false);
},{timeout:60000});

test("the number of workers follows the cores between the minimum and the maximum of the policy",()=>{
 const policy=FLEET_SIGNATURE_POOL_POLICY_V1;
 expect([1,2,4,6,8,10,16,64].map(cores=>fleetSignatureWorkersOfMachineV1(cores))).toEqual([1,1,1,2,2,3,4,4]);
 expect(policy.minimumWorkers).toBe(1);expect(policy.maximumWorkers).toBe(4);
},{timeout:60000});

test("the verifier answers 401 reasons identically with the pool and inline: accepted, replay, bad signature, other key",async()=>{
 const store=directory("store"),machine=(origin:string)=>{const root=directory(origin);mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins",origin),{recursive:true});return root;};
 const a=machine("g1-m01"),b=machine("g1-m02");for(const root of[a,b])await syncFleetIdentityV1({root});
 const pool=await started(2),run=async(signatures?:FleetSignatureCheckerV1)=>{
  const verifier=createFleetVerifierV1({registry:createFleetRegistryV1({storeRoot:store,group:"g1",ttlMilliseconds:0}),audience:"cache",adminOrigin:"g1-server",startedAtMs:0,...signatures===undefined?{}:{signatures}});
  const ask=(root:string,nonce:string,tamper?:(authorization:string)=>string)=>{const headers=loadFleetSignerV1(root,"cache-read")!.sign({audience:"cache",method:"GET",target:"/semio/cas/"+"1".repeat(64),nonce});return verifier.verify({method:"GET",target:"/semio/cas/"+"1".repeat(64),authorization:tamper===undefined?headers.authorization:tamper(headers.authorization!),content:headers["x-semio-content-sha256"]});};
  const forged=(authorization:string)=>authorization.replace(/ s=(.)/u,(_,first:string)=>" s="+(first==="A"?"B":"A"));
  const first=await ask(a,"nonce-0000000000001"),again=await ask(a,"nonce-0000000000001"),bad=await ask(a,"nonce-0000000000002",forged),swapped=await ask(b,"nonce-0000000000003",authorization=>authorization.replace("o=g1-m02","o=g1-m01"));
  return [first.ok,again.ok?"ok":again.reason,bad.ok?"ok":bad.reason,swapped.ok?"ok":swapped.reason,verifier.denied()];
 };
 const withPool=await run(pool),inline=await run();
 expect(withPool).toEqual(inline);expect(inline.slice(0,4)).toEqual([true,"replay","bad-signature","bad-signature"]);
},{timeout:60000});
