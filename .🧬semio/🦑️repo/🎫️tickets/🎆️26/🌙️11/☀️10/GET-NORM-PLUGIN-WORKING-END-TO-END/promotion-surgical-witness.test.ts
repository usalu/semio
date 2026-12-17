import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import ts from "typescript";
type SealedEntryV1={directory:string};
type SealedPolicyV1={lock:{leaderMaximumMilliseconds:number}};
const sealedPolicyV1:SealedPolicyV1={lock:{leaderMaximumMilliseconds:60000}};
const root=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated";
mkdirSync(root,{recursive:true});
const entries:string[]=[];const fresh=()=>{const directory=mkdtempSync(join(root,"promotion-claim-"));entries.push(directory);return {directory};};
afterAll(()=>{for(const directory of entries)rmSync(directory,{recursive:true,force:true});});
const processAliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return(error as{code?:string}).code==="EPERM";}};
export function claimBackgroundPromotionV1(entry:SealedEntryV1,now:number,policy:SealedPolicyV1=sealedPolicyV1,pid=process.pid):number|undefined{
 mkdirSync(entry.directory,{recursive:true});const file=join(entry.directory,"background.json");
 for(let attempt=0;attempt<3;attempt++){
  try{writeFileSync(file,JSON.stringify({pid,atMs:now}),{flag:"wx"});return undefined;}catch(error){if((error as{code?:string}).code!=="EEXIST")return undefined;}
  try{const value=JSON.parse(readFileSync(file,"utf8")) as{pid?:unknown;atMs?:unknown};if(Number.isSafeInteger(value.pid)&&typeof value.atMs==="number"&&now-value.atMs<policy.lock.leaderMaximumMilliseconds&&processAliveV1(value.pid as number))return value.pid as number;}catch{}
  try{rmSync(file,{force:true});}catch{}
 }
 return undefined;
}
/** 🛫️ Names the process that runs the claimed background promotion. */
export function nameBackgroundPromotionV1(entry:SealedEntryV1,pid:number,now:number):void{try{writeFileSync(join(entry.directory,"background.json"),JSON.stringify({pid,atMs:now}));}catch{}}

test("exact held functions claim, join, name, reclaim dead and expire",()=>{
 const entry=fresh();expect(claimBackgroundPromotionV1(entry,1000)).toBeUndefined();expect(claimBackgroundPromotionV1(entry,1001)).toBe(process.pid);
 nameBackgroundPromotionV1(entry,process.pid,1002);expect(claimBackgroundPromotionV1(entry,1003)).toBe(process.pid);
 expect(claimBackgroundPromotionV1(entry,61002)).toBeUndefined();
 nameBackgroundPromotionV1(entry,2147483646,5);expect(claimBackgroundPromotionV1(entry,6)).toBeUndefined();
});
test("failed launch leaves the live caller as the recorded owner",()=>{
 const entry=fresh();expect(claimBackgroundPromotionV1(entry,1000)).toBeUndefined();
 const recorded=JSON.parse(readFileSync(join(entry.directory,"background.json"),"utf8"));expect(recorded.pid).toBe(process.pid);
 expect(claimBackgroundPromotionV1(entry,1001)).toBe(process.pid);
});


const removeClaimUnderExclusiveLock=(entry:SealedEntryV1,pid:number,atMs:number)=>{
 const file=join(entry.directory,"background.json");
 try{const row=JSON.parse(readFileSync(file,"utf8"));if(row.pid===pid&&row.atMs===atMs)rmSync(file);}catch{}
};
test("failed launch cleanup removes only the owned record when serialized",()=>{
 const entry=fresh();expect(claimBackgroundPromotionV1(entry,1000)).toBeUndefined();
 removeClaimUnderExclusiveLock(entry,process.pid,1001);expect(claimBackgroundPromotionV1(entry,1001)).toBe(process.pid);
 removeClaimUnderExclusiveLock(entry,process.pid,1000);expect(claimBackgroundPromotionV1(entry,1002)).toBeUndefined();
});
test("an unlocked read and unlink can remove a successor claim",()=>{
 const entry=fresh(),file=join(entry.directory,"background.json");
 writeFileSync(file,JSON.stringify({pid:process.pid,atMs:1}));const observed=JSON.parse(readFileSync(file,"utf8"));
 writeFileSync(file,JSON.stringify({pid:42,atMs:2}));if(observed.pid===process.pid&&observed.atMs===1)rmSync(file);
 expect(()=>readFileSync(file,"utf8")).toThrow();
});


test("private candidate is additive and carries the independent pin root",()=>{
 const dir="/Users/ueli/.cache/semio-norms-custody/promotion-surgical-20261213T2014Z";
 const manifest=JSON.parse(readFileSync(join(dir,"manifest.json"),"utf8"));
 for(const name of ["promotion","trampoline","launch"]){
  const row=manifest[name],candidate=readFileSync(join(dir,`${name}.ts`),"utf8"),live=readFileSync(row.livePath,"utf8");
  const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
  expect(hash(live)).toBe(row.baseSha256);expect(hash(candidate)).toBe(row.candidateSha256);
  expect(ts.createSourceFile(`${name}.ts`,candidate,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS).parseDiagnostics).toHaveLength(0);
 }
 const candidate=readFileSync(join(dir,"promotion.ts"),"utf8"),held=readFileSync("/Users/ueli/.lv/o/3f08/s/source-bf30dda1/"+manifest.promotion.livePath,"utf8");
 const addition=held.slice(held.indexOf("/** 🛫️ Claims the one background promotion"),held.indexOf("/** 👑️ Whether a promotion is in flight"));
 expect(candidate.replace(addition,"")).toBe(readFileSync(manifest.promotion.livePath,"utf8"));
 const trampoline=readFileSync(join(dir,"trampoline.ts"),"utf8"),launch=readFileSync(join(dir,"launch.ts"),"utf8");
 expect(trampoline.replace("root,pinRoot,environment,readsGraph,...pin&&pinned?","root,environment,readsGraph,...pin&&pinned?")).toBe(readFileSync(manifest.trampoline.livePath,"utf8"));
 expect(launch.replace("root:string;pinRoot?:string;environment","root:string;environment").replace("[partitionRootVariableV1]:input.pinRoot??input.root","[partitionRootVariableV1]:input.root")).toBe(readFileSync(manifest.launch.livePath,"utf8"));
 expect(trampoline).toContain("root,pinRoot,environment,readsGraph");
 expect(launch).toContain("root:string;pinRoot?:string;environment");
 expect(launch).toContain("[partitionRootVariableV1]:input.pinRoot??input.root");
});
