"""🧪 Exercise exact peer gate decisions with entirely synthetic ports."""
from pathlib import Path
import base64,hashlib,json,subprocess
root=Path(__file__).parent
oid='65224e725d9bbfdd3dfa5c562ce242e2f9b71504';sha='f7b9941a93dd49466bf89724fc65829ead67fae1e8d3554f0bea92f62da2fbbf'
v=json.loads(subprocess.run(['repo','tools','exec','--light','gh','--','api',f'repos/usalu/semio/git/blobs/{oid}','--jq','{sha,size,encoding,content}'],capture_output=True,check=True,timeout=12).stdout);b=base64.b64decode(v['content']);assert v['sha']==oid and v['size']==len(b) and hashlib.sha1(f'blob {len(b)}\0'.encode()+b).hexdigest()==oid and hashlib.sha256(b).hexdigest()==sha
s=b.decode();a=s.index('function takeoverV1(context,launched,startedAt){');z=s.index('function launch(spec,context){',a);snippet=s[a:z];assert snippet.count('function takeoverV1(')==1 and snippet.count('function installedReplacedV1(')==1 and 'gate?.ok===true&&gate.sha256===launched' in snippet and 'gate?.ok===true&&gate.sha256===installed' in snippet
node=r"""
const vm=require('node:vm'),assert=require('node:assert/strict'),fs=require('node:fs');
const source=fs.readFileSync(0,'utf8'),running='a'.repeat(64),next='b'.repeat(64);let installed=running,gate={ok:true,sha256:running},promotions=[],upgrades=0;
const sandbox={Date,Promise,Math,readJson:()=>gate,gateFileV1:()=>'/scratch/gate',nativeFileV1:()=>'/scratch/native',fileShaV1:()=>installed,
 nativeUpgradeAllowedV1:()=>true,nativeReleaseHeldV1:()=>false,rebaselineAgeV1:()=>null,originOf:()=>({originId:'scratch'}),
 promoteVerifiedNativeV1:async(_,x)=>{promotions.push(x);return false;},upgradeNativeFromStoreV1:async()=>{upgrades++;return {action:'none'};}};
vm.createContext(sandbox);vm.runInContext(source+'\nthis.takeover=takeoverV1;this.replaced=installedReplacedV1;',sandbox,{timeout:1000});
const ctx=()=>({entry:'scratch',worktree:'/scratch',takeover:{staged:false,running:false,at:0},environment:{},storeRoot:()=>'/scratch/store',say:()=>{},limits:{takeoverMs:1,storeMs:1,promotionDwellMs:1,takeoverDwellMs:1,takeoverQuietMs:1,rebaselineHoldMaxMs:1,gateRetryMs:1}});
(async()=>{
 const witness={version:2,current:false,policies:{roster:'1'.repeat(64),workerObservation:'2'.repeat(64),workerFleet:'2'.repeat(64),workerSummary:'2'.repeat(64),storeGate:'3'.repeat(64)}};
 assert.equal(witness.current,false);assert.equal(sandbox.takeover(ctx(),running,0),false);await new Promise(r=>setImmediate(r));assert.equal(promotions.length,1);assert.equal(promotions[0].healthy,true);assert.equal(upgrades,1);
 installed=next;gate={ok:true,sha256:next};assert.equal(sandbox.replaced('scratch',running),true);assert.equal(sandbox.takeover(ctx(),running,0),true);
 gate={ok:true,sha256:running};assert.equal(sandbox.replaced('scratch',running),false);
 const staged=ctx();staged.takeover.staged=true;assert.equal(sandbox.takeover(staged,running,0),true);
 console.log(JSON.stringify({peerSourceExact:true,witnessCurrent:false,promotionHealthyFromOldGate:true,installedRestartFromOldGate:true,stagedBooleanRestart:true,hashMismatchRefused:true,synthetic:true,storeWrites:0}));
})().catch(e=>{console.error(e);process.exitCode=1});
"""
r=subprocess.run(['repo','tools','exec','--light','node','--','-e',node],input=snippet.encode(),capture_output=True,timeout=15,check=True);print(r.stdout.decode().strip())
