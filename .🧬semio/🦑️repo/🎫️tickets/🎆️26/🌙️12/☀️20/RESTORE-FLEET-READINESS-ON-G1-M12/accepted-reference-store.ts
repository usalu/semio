import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {closeSync,lstatSync,openSync,realpathSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {readVerifiedRecoveryCheckpointV1,type RecoveryCheckpointV1} from "./recovery-checkpoint.ts";

type Reference=Readonly<{revision:number;digest:string;group:string;authority:string;authorityKey:string;origin:string;ownerGeneration:string;rosterEpoch:string;nonce:string;replayKey:string;expires:number}>;
const replay=(row:RecoveryCheckpointV1)=>createHash("sha256").update(JSON.stringify([row.group,row.authority,row.origin,row.rosterEpoch,row.nonce])).digest("hex");
const same=(a:Reference|null,b:Reference|null)=>JSON.stringify(a)===JSON.stringify(b);

/** 🧪 Creates or opens only a generated scratch acceptance reference, never a live authority. */
export function scratchAcceptedStore(path:string,create:boolean,fault?:(point:string)=>void){
 const allowed=realpathSync(join(import.meta.dir,"🗑️generated")),parent=realpathSync(dirname(path)),inside=relative(allowed,parent);
 if(inside.startsWith("..")||resolve(allowed,inside)!==parent||dirname(resolve(path))!==parent)throw Error("generated scratch directory required");
 if(create){const fd=openSync(path,"wx",0o600);closeSync(fd);}
 const initial=lstatSync(path,{bigint:true});if(!initial.isFile()||initial.isSymbolicLink()||initial.nlink!==1n)throw Error("single regular database required");
 const db=new Database(path,{create:false,strict:true});
 const identity=()=>{const now=lstatSync(path,{bigint:true});if(!now.isFile()||now.isSymbolicLink()||now.nlink!==1n||now.dev!==initial.dev||now.ino!==initial.ino)throw Error("database identity changed");};
 identity();db.exec("PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; PRAGMA busy_timeout=1000;");
 if(create)db.exec("CREATE TABLE claims (key TEXT PRIMARY KEY, digest TEXT NOT NULL, expires INTEGER NOT NULL, used INTEGER NOT NULL CHECK(used IN (0,1))); CREATE TABLE current (id INTEGER PRIMARY KEY CHECK(id=1), revision INTEGER NOT NULL, digest TEXT NOT NULL, grp TEXT NOT NULL, authority TEXT NOT NULL, authorityKey TEXT NOT NULL, origin TEXT NOT NULL, ownerGeneration TEXT NOT NULL, rosterEpoch TEXT NOT NULL, nonce TEXT NOT NULL, replayKey TEXT NOT NULL, expires INTEGER NOT NULL);");
 const current=():Reference|null=>{identity();const row=db.query("SELECT revision,digest,grp AS 'group',authority,authorityKey,origin,ownerGeneration,rosterEpoch,nonce,replayKey,expires FROM current WHERE id=1").get() as Reference|null;identity();return row??null;};
 const transaction=<T>(fn:()=>T,kind:string):T=>{identity();db.exec("BEGIN IMMEDIATE");let committed=false;try{identity();const result=fn();identity();fault?.(`${kind}.beforeCommit`);db.exec("COMMIT");committed=true;fault?.(`${kind}.afterCommit`);identity();return result;}catch(error){if(!committed)try{db.exec("ROLLBACK");}catch{}throw error;}};
 return {
  close:()=>db.close(),
  inspect:current,
  claim:(digest:string,mode:"new"|"resume")=>async(key:string,expires:number)=>{
   try{return transaction(()=>{
    if(!/^[a-f0-9]{64}$/.test(key)||!/^[a-f0-9]{64}$/.test(digest)||!Number.isSafeInteger(expires))return false;
    if(mode==="new")return db.query("INSERT OR IGNORE INTO claims VALUES (?1,?2,?3,0)").run(key,digest,expires).changes===1;
    const held=current();return held!==null&&held.digest===digest&&held.replayKey===key&&held.expires===expires&&!!db.query("SELECT 1 FROM claims WHERE key=?1 AND digest=?2 AND expires=?3 AND used=1").get(key,digest,expires);
   },"claim");}catch{return false;}
  },
  advance:(checkpoint:RecoveryCheckpointV1,predecessor:Reference|null):Reference|undefined=>{
   try{return transaction(()=>{
    const issuer=readVerifiedRecoveryCheckpointV1(checkpoint),before=current();
    if(!issuer||!same(before,predecessor))return undefined;
    const key=replay(checkpoint),claim=db.query("SELECT 1 FROM claims WHERE key=?1 AND digest=?2 AND expires=?3 AND used=0").get(key,issuer.digest,checkpoint.expiresAtMs);
    if(!claim)return undefined;
    if(before&&(before.group!==issuer.group||before.authority!==issuer.authority||before.authorityKey!==issuer.authorityKey||before.origin!==checkpoint.origin))return undefined;
    const next:Reference={revision:(before?.revision??0)+1,digest:issuer.digest,group:issuer.group,authority:issuer.authority,authorityKey:issuer.authorityKey,origin:checkpoint.origin,ownerGeneration:checkpoint.ownerGeneration,rosterEpoch:checkpoint.rosterEpoch,nonce:checkpoint.nonce,replayKey:key,expires:checkpoint.expiresAtMs};
    db.query("INSERT OR REPLACE INTO current VALUES (1,?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)").run(next.revision,next.digest,next.group,next.authority,next.authorityKey,next.origin,next.ownerGeneration,next.rosterEpoch,next.nonce,next.replayKey,next.expires);
    if(db.query("UPDATE claims SET used=1 WHERE key=?1 AND used=0").run(key).changes!==1)throw Error("claim changed");
    return next;
   },"advance");}catch{return undefined;}
  },
  port:(anchor:Reference,clock:()=>number)=>()=>{
   try{const row=current(),now=clock();if(!row||!same(row,anchor)||!Number.isSafeInteger(now)||now>=row.expires)return undefined;return {version:1 as const,state:"accepted" as const,group:row.group,authority:row.authority,role:"admin" as const,authorityKey:row.authorityKey,checkpointSha256:row.digest};}catch{return undefined;}
  },
 };
}
