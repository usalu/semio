"""🧩 Generate an exact-base native bootstrap policy gate review artifact."""
from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import re

ticket=Path(__file__).parent
relative=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs')
base=ticket/'🗑️generated/nq/tree'/relative
raw=base.read_bytes()
if sha256(raw).hexdigest()!='2ef04edd75ced3656fd18999f452daaf6c3de27126ec138c8d80ebe0ad3b7284': raise ValueError('nq base changed')
old=raw.decode(); new=old
def replace(before,after):
    """🎯 Require every patch anchor to match exactly once."""
    global new
    if new.count(before)!=1: raise ValueError('anchor count '+str(new.count(before))+' '+before[:100])
    new=new.replace(before,after,1)

replace('promises as fs,statfsSync,closeSync,constants as fsConstants,','promises as fs,statfsSync,closeSync,fsyncSync,constants as fsConstants,')
replace('''const nativeReadinessPolicyV1=1;
const nativeGateQualifiedV1=(gate,digest)=>hex64V1(digest)&&gate?.version===1&&gate.ok===true&&gate.sha256===digest&&gate.nativeReadinessPolicy===nativeReadinessPolicyV1;''','''const nativePolicyOwnersV1=["roster","workerObservation","workerFleet","workerSummary"];
const nativeAuthorityRecordsV1=new WeakMap();
const nativeGateMemoryV1=new Map();
const nativeCheckedMemoryV1=new Map();
const nativeReadAuthorityRecordV1=token=>nativeAuthorityRecordsV1.get(token);
const nativeStagePathV1=entry=>join(entry,"native","stage.pending");
const nativeStageClearV1=entry=>{try{lstatSync(nativeStagePathV1(entry));return false;}catch(error){return error?.code==="ENOENT";}};
const nativeStagePointV1=point=>{};
// No authenticated expected-record issuer is wired. Only that port may mint a branded token.
const nativeAuthorityTokenV1=(entry,digest)=>undefined;
const nativePolicyShapeV1=value=>value!==null&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).sort().join()===nativePolicyOwnersV1.slice().sort().join()&&nativePolicyOwnersV1.every(key=>hex64V1(value[key]));
const nativeEvidenceShapeV1=value=>value!==null&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).sort().join()==="policies,version"&&value.version===1&&nativePolicyShapeV1(value.policies);
const nativeExpectedRecordV1=(entry,digest)=>{
 const token=nativeAuthorityTokenV1(entry,digest),record=token!==null&&typeof token==="object"?nativeReadAuthorityRecordV1(token):undefined;
 return record!==null&&typeof record==="object"&&!Array.isArray(record)&&Object.keys(record).sort().join()==="binarySha256,nativeSourceDigest,policies,sourceCutSha256,version"&&record.version===1&&record.binarySha256===digest&&hex64V1(record.binarySha256)&&hex64V1(record.sourceCutSha256)&&hex64V1(record.nativeSourceDigest)&&nativePolicyShapeV1(record.policies)?record:undefined;
};
const nativeAttestedV1=(expected,digest,source,evidence)=>expected!==undefined&&expected.binarySha256===digest&&source===expected.nativeSourceDigest&&nativeEvidenceShapeV1(evidence)&&nativePolicyOwnersV1.every(key=>evidence.policies[key]===expected.policies[key]);
const nativeGateKeyV1=gate=>JSON.stringify([gate.sha256,gate.sourceCutSha256,gate.nativeSourceDigest,gate.nativeReadinessPolicy]);
const nativeGateQualifiedV1=(gate,digest,entry)=>{if(!nativeStageClearV1(entry))return false;const expected=nativeExpectedRecordV1(entry,digest),proof=nativeGateMemoryV1.get(entry);return gate?.version===1&&gate.ok===true&&gate.sha256===digest&&gate.sourceCutSha256===expected?.sourceCutSha256&&nativeAttestedV1(expected,digest,gate.nativeSourceDigest,gate.nativeReadinessPolicy)&&proof?.key===nativeGateKeyV1(gate)&&proof.token===nativeAuthorityTokenV1(entry,digest);};''')
replace('healthy:nativeGateQualifiedV1(gate,launched),','healthy:nativeGateQualifiedV1(gate,launched,context.entry),')
replace('nativeGateQualifiedV1(gate,installed);','nativeGateQualifiedV1(gate,installed,entry);')
replace(''' if(word==="rust")candidates=[...environment.SEMIO_FLEET_REPO===undefined?[]:[environment.SEMIO_FLEET_REPO],own];
 else{const gate=readJson(gateFileV1(entry));candidates=nativeGateQualifiedV1(gate,fileShaV1(own))?[own]:[];}''',''' const gate=readJson(gateFileV1(entry));
 if(word==="rust")candidates=[...environment.SEMIO_FLEET_REPO===undefined?[]:[environment.SEMIO_FLEET_REPO],own].filter(file=>nativeGateQualifiedV1(gate,fileShaV1(file),entry));
 else candidates=nativeGateQualifiedV1(gate,fileShaV1(own),entry)?[own]:[];''')
replace('const finish=(failure,digest=null)=>{if(finished)return;finished=true;clearTimeout(timer);done({failure,digest});};','const finish=(failure,digest=null,nativeReadinessPolicy=undefined)=>{if(finished)return;finished=true;clearTimeout(timer);done({failure,digest,nativeReadinessPolicy});};')
replace('''    if(record.version!==1||record.nativeReadinessPolicy!==nativeReadinessPolicyV1)return finish("self-check lacks native readiness policy evidence");
    return finish(undefined,hex64V1(record.digest)?record.digest:null);''','''    if(record.version!==1||!hex64V1(record.digest)||!nativeEvidenceShapeV1(record.nativeReadinessPolicy))return finish("self-check lacks native readiness policy evidence");
    return finish(undefined,record.digest,record.nativeReadinessPolicy);''')
replace('''const selfCheckV1=async(file,limits,environment)=>(await selfCheckRecordV1(file,limits,environment)).failure;

const writeGateV1=(entry,value)=>{try{writeAtomic(gateFileV1(entry),JSON.stringify({version:1,...value,...value.ok?{nativeReadinessPolicy:nativeReadinessPolicyV1}:{},atMs:Date.now()}));}catch{}};''','''const writeGateV1=(entry,value)=>{nativeGateMemoryV1.delete(entry);try{writeAtomic(gateFileV1(entry),JSON.stringify({version:1,...value,atMs:Date.now()}));if(value.ok===true)nativeGateMemoryV1.set(entry,{key:nativeGateKeyV1(value),token:nativeAuthorityTokenV1(entry,value.sha256)});return true;}catch{return false;}};''')
replace(''' const identical=fileShaV1(target)===digest;
 if(identical&&nativeGateQualifiedV1(readJson(gateFileV1(entry)),digest)){''',''' const expected=nativeExpectedRecordV1(entry,digest);
 if(expected===undefined)return {action:"refused",digest,sourceDigest:null,reason:"no authenticated expected native policy"};
 const authority=nativeAuthorityTokenV1(entry,digest);
 const identical=fileShaV1(target)===digest;
 if(identical&&nativeGateQualifiedV1(readJson(gateFileV1(entry)),digest,entry)){''')
replace(''' const {failure,digest:reported}=await selfCheckRecordV1(fresh,limits,environment);
 if(failure!==undefined){''',''' const {failure,digest:reported,nativeReadinessPolicy}=await selfCheckRecordV1(fresh,limits,environment);
 if(failure!==undefined){''')
replace(''' const source=reported;
 if(identical){''',''' const source=reported;
 const currentExpected=nativeExpectedRecordV1(entry,digest);
 if(fileShaV1(fresh)!==digest||nativeAuthorityTokenV1(entry,digest)!==authority||!nativeAttestedV1(currentExpected,digest,source,nativeReadinessPolicy)||JSON.stringify(currentExpected)!==JSON.stringify(expected)){rmSync(fresh,{force:true});return {action:"refused",digest,sourceDigest:source,reason:"native policy attestation mismatch"};}
 const gateRecord={ok:true,sha256:digest,reason:"",sourceCutSha256:currentExpected.sourceCutSha256,nativeSourceDigest:source,nativeReadinessPolicy};
 if(identical){''')
replace('''  try{writeAtomic(digestFile,source??digest);writeGateV1(entry,{ok:true,sha256:digest,reason:""});}catch(error){return {action:"refused",digest,sourceDigest:source,reason:text(error)};}''','''  try{writeAtomic(digestFile,source);if(!writeGateV1(entry,gateRecord))throw Error("native gate write failed");}catch(error){nativeGateMemoryV1.delete(entry);return {action:"refused",digest,sourceDigest:source,reason:text(error)};}''')
replace('''  if(process.platform==="win32"&&existsSync(target))renameSync(target,join(dirname(target),`.repo.${token}.old`));
  renameSync(fresh,target);
  writeAtomic(digestFile,source??digest);
  writeGateV1(entry,{ok:true,sha256:digest,reason:""});''','''  if(!writeGateV1(entry,gateRecord))throw Error("native gate write failed");
  if(process.platform==="win32"&&existsSync(target))renameSync(target,join(dirname(target),`.repo.${token}.old`));
  renameSync(fresh,target);
  writeAtomic(digestFile,source);''')
replace('''}catch(error){rmSync(fresh,{force:true});return {action:"refused",digest,sourceDigest:source,reason:text(error)};}''','''}catch(error){nativeGateMemoryV1.delete(entry);rmSync(fresh,{force:true});return {action:"refused",digest,sourceDigest:source,reason:text(error)};}''')
replace(''' const expected=nativeExpectedRecordV1(entry,digest);
 if(expected===undefined)return {action:"refused",digest,sourceDigest:null,reason:"no authenticated expected native policy"};''',''' if(!nativeStageClearV1(entry))return {action:"refused",digest,sourceDigest:null,reason:"native stage recovery is pending"};
 const expected=nativeExpectedRecordV1(entry,digest);
 if(expected===undefined)return {action:"refused",digest,sourceDigest:null,reason:"no authenticated expected native policy"};''')
replace(''' const token=randomBytes(4).toString("hex"),fresh=join(dirname(target),`.repo.${token}.new`);
 try{mkdirSync(dirname(target),{recursive:true});writeFileSync(fresh,data);chmodSync(fresh,0o755);}catch(error){rmSync(fresh,{force:true});return {action:"refused",digest,sourceDigest:null,reason:text(error)};}''',''' const token=randomBytes(4).toString("hex"),fresh=join(dirname(target),`.repo.${token}.new`);
 let madeFresh=false;
 try{mkdirSync(dirname(target),{recursive:true});writeFileSync(fresh,data,{flag:"wx"});madeFresh=true;chmodSync(fresh,0o755);}catch(error){if(madeFresh)rmSync(fresh,{force:true});return {action:"refused",digest,sourceDigest:null,reason:text(error)};}''')
stage_start=new.index(' const gateRecord={ok:true,sha256:digest,reason:"",sourceCutSha256:currentExpected.sourceCutSha256,nativeSourceDigest:source,nativeReadinessPolicy};')
stage_end=new.index('\n/** 📤️ Where an install publishes',stage_start)
new=new[:stage_start]+''' const gateRecord={ok:true,sha256:digest,reason:"",sourceCutSha256:currentExpected.sourceCutSha256,nativeSourceDigest:source,nativeReadinessPolicy};
 const committed=nativeCommitStageV1(entry,{fresh,target,digestFile,source,gateRecord,digest,identical,token,authority,expected});
 if(!committed.ok)return {action:"refused",digest,sourceDigest:source,reason:committed.reason};
 if(identical)return {action:"current",digest,sourceDigest:source};
 say(`The native binary ${digest.slice(0,12)} is staged; the daemon restarts onto it / Die native Binärdatei ${digest.slice(0,12)} ist bereitgestellt; der Daemon startet mit ihr neu`);
 return {action:"staged",digest,sourceDigest:source};
}
''' +new[stage_end:]
helper='''/** 🧰 Preserve and fence all native stage preimages until commit or explicit recovery. */
function nativeCommitStageV1(entry,{fresh,target,digestFile,source,gateRecord,digest,identical,token,authority,expected}){
 const directory=dirname(target),pending=nativeStagePathV1(entry),gate=gateFileV1(entry),saved=join(directory,`stage.saved.${token}`);
 const sync=path=>{const fd=openSync(path,"r");try{fsyncSync(fd);}finally{closeSync(fd);}};
 const durable=(path,body,mode=0o600)=>{const temporary=join(directory,`.stage.${randomBytes(8).toString("hex")}.tmp`);let made=false,fd;
  try{fd=openSync(temporary,"wx",mode);made=true;writeFileSync(fd,body);fsyncSync(fd);closeSync(fd);fd=undefined;renameSync(temporary,path);sync(directory);}
  catch(error){if(fd!==undefined)closeSync(fd);if(made)try{rmSync(temporary,{force:true});}catch{}throw error;}};
 const state=(path,name)=>{let before;try{before=lstatSync(path);}catch(error){if(error?.code==="ENOENT")return {exists:false};throw error;}if(!before.isFile()||before.isSymbolicLink())throw Error("nonregular stage preimage");
   const copy=join(pending,name),bytes=join(pending,name+".bytes");linkSync(path,copy);copyFileSync(path,bytes,fsConstants.COPYFILE_EXCL|(fsConstants.COPYFILE_FICLONE??0));sync(copy);sync(bytes);
   const hash=fileShaV1(copy),after=lstatSync(path),linked=lstatSync(copy);
   if(hash===undefined||hash!==fileShaV1(path)||hash!==fileShaV1(bytes)||before.dev!==after.dev||before.ino!==after.ino||before.dev!==linked.dev||before.ino!==linked.ino||before.size!==after.size||before.mode!==after.mode||before.uid!==after.uid||before.gid!==after.gid||after.nlink!==before.nlink+1||before.mtimeMs!==after.mtimeMs)throw Error("stage preimage changed");
   return {exists:true,hash,mode:before.mode&0o777,copy,bytes};};
 const current=path=>{try{const s=lstatSync(path);if(!s.isFile()||s.isSymbolicLink())throw Error("ambiguous stage path");const hash=fileShaV1(path);if(!hex64V1(hash))throw Error("unreadable stage path");return hash;}catch(error){if(error?.code==="ENOENT")return undefined;throw error;}};
 const restore=(path,old,written)=>{const seen=current(path);if(seen===(old.exists?old.hash:undefined))return;
  if(seen!==written)throw Error("stage path changed during rollback");
  if(!old.exists){rmSync(path);sync(directory);return;}
  if(fileShaV1(old.copy)!==old.hash||fileShaV1(old.bytes)!==old.hash)throw Error("stage custody changed");
  const tmp=join(directory,`.restore.${randomBytes(8).toString("hex")}.tmp`);linkSync(old.copy,tmp);renameSync(tmp,path);sync(directory);};
 let snapshots,gateBody,committed=false,moved=false;
 nativeGateMemoryV1.delete(entry);
 try{
  mkdirSync(pending,{mode:0o700});sync(directory);
  snapshots={target:state(target,"target.old"),digest:state(digestFile,"digest.old"),gate:state(gate,"gate.old")};
  const manifest=JSON.stringify({version:1,digest,source,fresh:basename(fresh),snapshots:Object.fromEntries(Object.entries(snapshots).map(([key,value])=>[key,{exists:value.exists,hash:value.hash??null}]))});
  durable(join(pending,"manifest.json"),manifest);sync(pending);nativeStagePointV1("backup");
  sync(fresh);durable(digestFile,source);nativeStagePointV1("after-digest");
  gateBody=JSON.stringify({version:1,...gateRecord,atMs:Date.now()});durable(gate,gateBody);nativeStagePointV1("after-gate");
  if(!identical){
   if(process.platform==="win32"&&snapshots.target.exists)renameSync(target,join(pending,"target.original"));
   renameSync(fresh,target);sync(target);sync(directory);
  }
  nativeStagePointV1("after-target");
  if(fileShaV1(target)!==digest||nativeAuthorityTokenV1(entry,digest)!==authority||JSON.stringify(nativeExpectedRecordV1(entry,digest))!==JSON.stringify(expected))throw Error("stage changed before commit");
  nativeStagePointV1("before-commit");
  mkdirSync(saved,{mode:0o700});renameSync(pending,join(saved,"custody"));moved=true;sync(saved);sync(directory);committed=true;
  nativeGateMemoryV1.set(entry,{key:nativeGateKeyV1(gateRecord),token:authority});
  if(identical)try{rmSync(fresh,{force:true});}catch{}
  return {ok:true};
 }catch(error){
  nativeGateMemoryV1.delete(entry);
  if(error?.crash===true||moved||committed||snapshots===undefined)return {ok:false,reason:`stage held for recovery: ${text(error)}`};
  try{
   nativeStagePointV1("rollback");
   restore(target,snapshots.target,digest);restore(digestFile,snapshots.digest,sha(source));
   if(gateBody!==undefined)restore(gate,snapshots.gate,sha(gateBody));
   mkdirSync(saved,{mode:0o700});renameSync(pending,join(saved,"custody"));sync(saved);sync(directory);
   try{rmSync(fresh,{force:true});}catch{}
   return {ok:false,reason:`stage rolled back: ${text(error)}`};
  }catch(rollback){return {ok:false,reason:`stage held for recovery: ${text(rollback)}`};}
 }
}

'''
anchor='/** 🚚️ Stages `file` as the native daemon binary of `entry`'
if new.count(anchor)!=1: raise ValueError('stage helper anchor')
new=new.replace(anchor,helper+anchor,1)
replace('''export async function nativeSelfCheckV1(file,environment,limits){const {failure,digest}=await selfCheckRecordV1(file,limits,environment);return failure===undefined?{ok:true,digest}:{ok:false,digest:null,reason:failure};}''','''export async function nativeSelfCheckV1(file,environment,limits,entry){
 const key=JSON.stringify([entry,file]);nativeCheckedMemoryV1.delete(key);
 if(!nativeStageClearV1(entry))return {ok:false,digest:null,reason:"native stage recovery is pending"};
 const artifact=fileShaV1(file),expected=nativeExpectedRecordV1(entry,artifact);if(expected===undefined)return {ok:false,digest:null,reason:"no authenticated expected native policy"};const authority=nativeAuthorityTokenV1(entry,artifact);
 const {failure,digest,nativeReadinessPolicy}=await selfCheckRecordV1(file,limits,environment),current=nativeExpectedRecordV1(entry,artifact);
 if(failure!==undefined||fileShaV1(file)!==artifact||nativeAuthorityTokenV1(entry,artifact)!==authority||JSON.stringify(current)!==JSON.stringify(expected)||!nativeAttestedV1(current,artifact,digest,nativeReadinessPolicy))return {ok:false,digest:null,reason:failure??"native policy attestation mismatch"};
 nativeCheckedMemoryV1.set(key,{sha256:artifact,sourceCutSha256:current.sourceCutSha256,nativeSourceDigest:digest,nativeReadinessPolicy,authority});return {ok:true,digest,nativeReadinessPolicy};
}''')
replace('''promoteVerifiedNativeV1(store,{launched,uptimeMs,rebaselineAgeMs,healthy:nativeGateQualifiedV1(gate,launched,context.entry),''','''promoteVerifiedNativeV1(store,{authorityEntry:context.entry,launched,uptimeMs,rebaselineAgeMs,healthy:nativeGateQualifiedV1(gate,launched,context.entry),''')
replace('''export async function promoteVerifiedNativeV1(store,{launched,uptimeMs,rebaselineAgeMs,healthy,flight,milliseconds,nowMs=Date.now(),policy=nativePublicationV1}){
 if(typeof launched!=="string")return false;''','''export async function promoteVerifiedNativeV1(store,{authorityEntry,launched,uptimeMs,rebaselineAgeMs,healthy,flight,milliseconds,nowMs=Date.now(),policy=nativePublicationV1}){
 if(typeof launched!=="string"||typeof authorityEntry!=="string"||fileShaV1(nativeFileV1(authorityEntry))!==launched||!nativeGateQualifiedV1(readJson(gateFileV1(authorityEntry)),launched,authorityEntry))return false;''')
replace(''' if(row===undefined||row.withdrawn!==null||!nativePromotionDueV1({uptimeMs,running:launched,sha256:row.sha256,healthy,promoted:row.promoted,rebaselineAgeMs},{...nativePublicationV1,...policy}))return false;''',''' if(row===undefined||row.withdrawn!==null||!nativeGateQualifiedV1(readJson(gateFileV1(authorityEntry)),launched,authorityEntry)||fileShaV1(nativeFileV1(authorityEntry))!==launched||!nativePromotionDueV1({uptimeMs,running:launched,sha256:row.sha256,healthy,promoted:row.promoted,rebaselineAgeMs},{...nativePublicationV1,...policy}))return false;''')
replace('await timed(fs.rename(part,file),milliseconds);','if(!nativeGateQualifiedV1(readJson(gateFileV1(authorityEntry)),launched,authorityEntry)||fileShaV1(nativeFileV1(authorityEntry))!==launched){await fs.rm(part,{force:true});return false;}await timed(fs.rename(part,file),milliseconds);')
replace('''export function promoteNativeV1(store,{target=targetV1(),sha256,flight,nowMs=Date.now()}){
 if(typeof flight''','''export function promoteNativeV1(store,{authorityEntry,target=targetV1(),sha256,flight,nowMs=Date.now()}){
 if(typeof authorityEntry!=="string")throw Error("no authenticated native promotion authority");
 if(typeof flight''')
replace(''' if(row===undefined)throw Error(`no published native binary${sha256===undefined?"":` ${sha256.slice(0,12)}`} of ${target}`);
 if(row.withdrawn!==null)''',''' if(row===undefined)throw Error(`no published native binary${sha256===undefined?"":` ${sha256.slice(0,12)}`} of ${target}`);
 if(fileShaV1(nativeFileV1(authorityEntry))!==row.sha256||!nativeGateQualifiedV1(readJson(gateFileV1(authorityEntry)),row.sha256,authorityEntry))throw Error("native promotion is not attested");
 if(row.withdrawn!==null)''')
replace('''export function publishNativeV1(store,file,{target=targetV1(),sourceDigest=null,generation=null,publisher,nowMs=Date.now(),release=undefined}){
 const policy=nativePublicationV1,data=readFileSync(file),digest=sha(data),windows=target.startsWith("win32");''','''export function publishNativeV1(store,file,{authorityEntry,target=targetV1(),sourceDigest=null,generation=null,publisher,nowMs=Date.now(),release=undefined}){
 const policy=nativePublicationV1,data=readFileSync(file),digest=sha(data),windows=target.startsWith("win32");
 const expected=nativeExpectedRecordV1(authorityEntry,digest),checked=nativeCheckedMemoryV1.get(JSON.stringify([authorityEntry,file]));
 if(!nativeStageClearV1(authorityEntry)||!checked||checked.authority!==nativeAuthorityTokenV1(authorityEntry,digest)||checked.sha256!==digest||checked.sourceCutSha256!==expected?.sourceCutSha256||sourceDigest!==checked.nativeSourceDigest||!nativeAttestedV1(expected,digest,checked.nativeSourceDigest,checked.nativeReadinessPolicy))throw Error("native publication is not attested");''')
replace(''' const known=nativeRecordsV1(store,target).find(row=>row.sha256===digest);''',''' if(JSON.stringify(nativeExpectedRecordV1(authorityEntry,digest))!==JSON.stringify(expected)||fileShaV1(file)!==digest)throw Error("native publication authority changed");
 const known=nativeRecordsV1(store,target).find(row=>row.sha256===digest);''')
replace(''' const base=join(store,...policy.directory,target),name=`${String(nowMs).padStart(policy.timeDigits,"0")}-${digest.slice(0,16)}`,temporary=join(base,`.${name}.${process.pid}.tmp`),binary=process.platform==="win32"?"repo.exe":"repo";''',''' if(JSON.stringify(nativeExpectedRecordV1(authorityEntry,digest))!==JSON.stringify(expected)||fileShaV1(file)!==digest)throw Error("native publication authority changed");
 const base=join(store,...policy.directory,target),name=`${String(nowMs).padStart(policy.timeDigits,"0")}-${digest.slice(0,16)}`,temporary=join(base,`.${name}.${process.pid}.tmp`),binary=process.platform==="win32"?"repo.exe":"repo";''')
start=new.index('export async function gateNativeV1('); end=new.index('\n/** 🩺️ Why the daemon child',start)
new=new[:start]+'''export async function gateNativeV1(entry,store,environment,limits,say=()=>{}){
 if(!nativeStageClearV1(entry))return false;
 const file=nativeFileV1(entry),gate=readJson(gateFileV1(entry)),now=Date.now();
 const present=fileShaV1(file);
 // No unauthenticated store offer may install a new executable through this gate.
 if(present===undefined)return false;
 const expected=nativeExpectedRecordV1(entry,present);
 if(expected===undefined)return false;
 const authority=nativeAuthorityTokenV1(entry,present);
 if(nativeGateQualifiedV1(gate,present,entry))return true;
 if(gate?.ok===false&&gate.sha256===present&&now-gate.atMs<limits.gateRetryMs)return false;
 const {failure,digest,nativeReadinessPolicy}=await selfCheckRecordV1(file,limits,environment);
 const currentExpected=nativeExpectedRecordV1(entry,present);
 const valid=failure===undefined&&fileShaV1(file)===present&&nativeAuthorityTokenV1(entry,present)===authority&&JSON.stringify(currentExpected)===JSON.stringify(expected)&&nativeAttestedV1(currentExpected,present,digest,nativeReadinessPolicy);
 if(!valid){writeGateV1(entry,{ok:false,sha256:present,reason:failure??"native policy attestation mismatch"});return false;}
 return writeGateV1(entry,{ok:true,sha256:present,reason:"",sourceCutSha256:currentExpected.sourceCutSha256,nativeSourceDigest:digest,nativeReadinessPolicy});
}
''' +new[end:]
output=ticket/'🗑️generated'; name=relative.as_posix()
diff=''.join(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),'a/'+name,'b/'+name))
(output/'native-policy-bootstrap.patch').write_text(diff)
test_hook='''const nativeTestTokensV1=new Map();
export const testNativeAuthorityV1=(entry,token)=>nativeTestTokensV1.set(entry,token);
const nativeAuthorityTokenV1=(entry,digest)=>nativeTestTokensV1.get(entry);'''
tested=new.replace('const nativeAuthorityTokenV1=(entry,digest)=>undefined;',test_hook)
if tested==new: raise ValueError('test injection')
tested=tested.replace('const nativeStagePointV1=point=>{};','''let nativeTestFaultsV1=new Set(),nativeTestObserverV1=()=>{};
export const testNativeStageFaultV1=(points,observer=()=>{})=>{nativeTestFaultsV1=new Set(points);nativeTestObserverV1=observer;};
const nativeStagePointV1=point=>{nativeTestObserverV1(point);if(nativeTestFaultsV1.has(`crash:${point}`)){const error=Error("simulated crash");error.crash=true;throw error;}if(nativeTestFaultsV1.has(point))throw Error(`simulated ${point}`);};''')
tested=tested.replace('const nativeReadAuthorityRecordV1=token=>nativeAuthorityRecordsV1.get(token);','const nativeReadAuthorityRecordV1=token=>readVerifiedNativeExpectedV1(token);')
tested=tested.replace('#!/usr/bin/env bun\n','#!/usr/bin/env bun\nimport {readVerifiedNativeExpectedV1} from "'+str((ticket/'native-policy-authority.ts').resolve())+'";\n',1)
def imported(match):
    """🧭 Resolve test imports from the stage, falling back to existing repository modules."""
    path=(base.parent/match[2]).resolve()
    if not path.exists(): path=((Path.cwd()/relative).parent/match[2]).resolve()
    return match[1]+str(path)+match[3]
tested=re.sub(r'((?:from\s*|import\s*\()["\x27])(\.\.?/[^"\x27]+)(["\x27])',imported,tested)
(output/'native-policy-bootstrap-test-candidate.mjs').write_text(tested)
held=re.sub(r'((?:from\s*|import\s*\()["\x27])(\.\.?/[^"\x27]+)(["\x27])',imported,new)
(output/'native-policy-bootstrap-held-candidate.mjs').write_text(held)
print('base',sha256(raw).hexdigest(),'patch',sha256(diff.encode()).hexdigest())
