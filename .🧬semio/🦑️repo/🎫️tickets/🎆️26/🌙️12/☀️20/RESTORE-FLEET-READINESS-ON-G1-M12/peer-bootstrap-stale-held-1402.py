"""🧪 Exercise exact peer-held takeover candidate with synthetic, revocable ports."""
from pathlib import Path
import base64,hashlib,json,re,subprocess
root=Path(__file__).parent;oid='65224e725d9bbfdd3dfa5c562ce242e2f9b71504';v=json.loads(subprocess.run(['repo','tools','exec','--light','gh','--','api',f'repos/usalu/semio/git/blobs/{oid}','--jq','{sha,size,encoding,content}'],capture_output=True,check=True,timeout=12).stdout);b=base64.b64decode(v['content']);assert v['size']==len(b) and hashlib.sha1(f'blob {len(b)}\0'.encode()+b).hexdigest()==oid and hashlib.sha256(b).hexdigest()=='f7b9941a93dd49466bf89724fc65829ead67fae1e8d3554f0bea92f62da2fbbf'
p=(root/'🗑️generated/peer-stale-gate-held-1401.patch').read_bytes();assert hashlib.sha256(p).hexdigest()=='0647bbb8d2e5ee9c77eee56ca764c0ded0ecd90673202f88bcb33296a05e72cb';lines=p.decode().splitlines(keepends=True);assert lines[0].startswith('--- a/') and lines[1].startswith('+++ b/');src=b.decode().splitlines(keepends=True);i=2;pos=0;out=[]
while i<len(lines):
 m=re.match(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',lines[i]);assert m;j=int(m.group(1))-1;assert j>=pos;out+=src[pos:j];pos=j;old=new=0;i+=1
 while i<len(lines) and not lines[i].startswith('@@ '):
  x=lines[i];assert x[0] in ' +-'
  if x[0] in ' -':assert src[pos]==x[1:];pos+=1;old+=1
  if x[0] in ' +':out.append(x[1:]);new+=1
  i+=1
 assert old==int(m.group(2) or 1) and new==int(m.group(4) or 1)
out+=src[pos:];source=''.join(out);assert hashlib.sha256(source.encode()).hexdigest()=='bac3d1d6c89a7ab6533c6f0018cae3b1277d144fbdfa0ba2420a120e21bfe6c2'
check=subprocess.run(['repo','tools','exec','--light','node','--','--input-type=module','--check'],input=source.encode(),capture_output=True,timeout=12);assert check.returncode==0,check.stderr.decode()
a=source.index('function qualifiedNativeCurrentV1(');z=source.index('function launch(spec,context){',a);snippet=source[a:z]
node=r"""
const vm=require('vm'),assert=require('assert/strict'),fs=require('fs');const source=fs.readFileSync(0,'utf8'),running='a'.repeat(64),next='b'.repeat(64);let installed=next,gate={ok:true,sha256:next},active=true,held=false,promotions=0,upgrades=0;const proof=Object.freeze({});
const sandbox={Date,Promise,Math,readJson:()=>gate,gateFileV1:()=>'/scratch/gate',nativeFileV1:()=>'/scratch/native',fileShaV1:()=>installed,nativeUpgradeAllowedV1:()=>true,nativeReleaseHeldV1:()=>held,promoteVerifiedNativeV1:()=>{promotions++;},upgradeNativeFromStoreV1:()=>{upgrades++;}};
vm.createContext(sandbox);vm.runInContext(source+'\nthis.takeover=takeoverV1;',sandbox,{timeout:1000});
const ctx=()=>({entry:'scratch',worktree:'/scratch',takeover:{staged:true,running:false,at:0},environment:{},storeRoot:()=>'/scratch/store',limits:{takeoverMs:1},qualifyNative:async()=>proof,nativeAuthorityCurrent:(p,s)=>active&&p===proof&&s===next});
const flush=()=>new Promise(r=>setImmediate(r));
(async()=>{
 let c=ctx();delete c.qualifyNative;assert.equal(sandbox.takeover(c,running,0),false);assert.equal(c.takeover.staged,false);
 c=ctx();assert.equal(sandbox.takeover(c,running,0),false);await flush();assert.equal(sandbox.takeover(c,running,0),true);
 c=ctx();active=true;assert.equal(sandbox.takeover(c,running,0),false);await flush();active=false;assert.equal(sandbox.takeover(c,running,0),false);
 c=ctx();active=true;assert.equal(sandbox.takeover(c,running,0),false);await flush();gate={ok:true,sha256:running};assert.equal(sandbox.takeover(c,running,0),false);gate={ok:true,sha256:next};
 c=ctx();let resolve;c.qualifyNative=()=>new Promise(r=>resolve=r);assert.equal(sandbox.takeover(c,running,0),false);await flush();active=false;resolve(proof);await flush();assert.equal(sandbox.takeover(c,running,0),false);
 c=ctx();active=true;assert.equal(sandbox.takeover(c,running,0),false);await flush();installed='c'.repeat(64);assert.equal(sandbox.takeover(c,running,0),false);installed=next;
 c=ctx();held=true;assert.equal(sandbox.takeover(c,running,0),false);held=false;assert.equal(promotions,0);assert.equal(upgrades,0);
 console.log(JSON.stringify({exactPeerPatch:true,nodeSyntax:true,qualifiedRestart:true,noProviderHeld:true,stagedRequalified:true,revokedAfterAwait:true,gateAndBinaryRechecked:true,promotionAndUpgradeDisabled:true,synthetic:true}));
})().catch(e=>{console.error(e);process.exitCode=1});
"""
r=subprocess.run(['repo','tools','exec','--light','node','--','-e',node],input=snippet.encode(),capture_output=True,timeout=15,check=True);print(r.stdout.decode().strip())
