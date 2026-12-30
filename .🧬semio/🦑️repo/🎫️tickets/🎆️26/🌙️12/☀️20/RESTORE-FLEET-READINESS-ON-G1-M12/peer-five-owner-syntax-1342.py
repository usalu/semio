"""🌿 Parse peer-pinned Rust candidate sections in memory."""
from pathlib import Path
import base64,hashlib,json,re,subprocess
root=Path(__file__).parent;g=root/'🗑️generated';receipt=(g/'authenticated-peer-native-seams-1341.json').read_bytes();assert hashlib.sha256(receipt).hexdigest()=='76bb7e62839aa2ec10883efac3e0c719a961ef3179cbeb8a945194ab8c4974e4';records=json.loads(receipt)['records'];pins={x['path']:(x['peerSha256'],None) for x in records};base='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/';pins[base+'🩺️why-not-ready/🦀️.rs']=('7b533b03e951008aa6925229203930652e062a431f5e00911ce56220c99cf411','e17cc9ea54eedc0499e2ecfe68ca4431efdfe6d0');pins[base+'⌨️command/🦀️.rs']=('1d9e688aac70dd8c21cf2fb9655b99fb9f8c71d0d1d85ec6c1d0a5a298ffdb4e','112e6fa4a8d9d0f7f60763b64dd922526ba4f7a0');patches={'peer-five-owner-composition-1341.patch':'d678abab5707f0490b9c07537f83bc6b55578dc8a83ca9e97147d808f9eb0b73','peer-five-owner-seams-1341.patch':'86ed4d87ae121537e9a9bf18f45049f0b1de958af022cae2278672ba4f8bb46f'};payload=[]
for patch,expected in patches.items():
 data=(g/patch).read_bytes();assert hashlib.sha256(data).hexdigest()==expected;lines=data.decode().splitlines(keepends=True);i=0
 while i<len(lines):
  assert lines[i].startswith('--- a/');name=lines[i][6:].rstrip('\n');i+=1;assert lines[i]=='+++ b/'+name+'\n';i+=1;sha,oid=pins[name]
  if oid:
   v=json.loads(subprocess.run(['repo','tools','exec','--light','gh','--','api',f'repos/usalu/semio/git/blobs/{oid}','--jq','{sha,size,encoding,content}'],capture_output=True,check=True,timeout=12).stdout);b=base64.b64decode(v['content']);assert v['sha']==oid and v['size']==len(b) and hashlib.sha1(f'blob {len(b)}\0'.encode()+b).hexdigest()==oid
  else:b=Path(name).read_bytes()
  assert hashlib.sha256(b).hexdigest()==sha;src=b.decode().splitlines(keepends=True);pos=0;out=[]
  while i<len(lines) and lines[i].startswith('@@ '):
   m=re.match(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',lines[i]);assert m;start=int(m.group(1))-1;assert start>=pos;out+=src[pos:start];pos=start;old=new=0;i+=1
   while i<len(lines) and not lines[i].startswith(('@@ ','--- a/')):
    x=lines[i];assert x[0] in ' +-';s=x[1:]
    if x[0] in ' -':assert src[pos]==s;pos+=1;old+=1
    if x[0] in ' +':out.append(s);new+=1
    i+=1
   assert old==int(m.group(2) or 1) and new==int(m.group(4) or 1)
  out+=src[pos:];text=''.join(out);payload.append({'path':name,'text':text,'sha256':hashlib.sha256(text.encode()).hexdigest()})
assert len(payload)==6 and len({x['path'] for x in payload})==6
grammar=g/'rust-0.24.2.wasm';runtime=g/'rust-parser-runtime-02510/tree-sitter.cjs';assert hashlib.sha256(grammar.read_bytes()).hexdigest()=='24c89bd9252255e4aebbcbd7d2d308bd92c86dd95a130fdc80efa49577b8d738'
script="const t=require(process.argv[2]),fs=require('fs'),c=require('crypto');(async()=>{let P=t.Parser||t;await P.init();let p=new P();p.setLanguage(await (t.Language||P.Language).load(process.argv[1]));let bad=n=>typeof n.hasError==='function'?n.hasError():n.hasError;if(!bad(p.parse('fn broken( {').rootNode))throw Error('negative control');for(let x of JSON.parse(fs.readFileSync(0,'utf8'))){if(c.createHash('sha256').update(x.text).digest('hex')!==x.sha256||bad(p.parse(x.text).rootNode))throw Error(x.path);console.log(JSON.stringify({sha256:x.sha256,syntax:'passed'}));}})().catch(e=>{console.error(e);process.exitCode=1});"
result=subprocess.run(['repo','tools','exec','--light','node','--','-e',script,str(grammar.resolve()),str(runtime.resolve())],input=json.dumps(payload).encode(),timeout=20);assert result.returncode==0
print(json.dumps({'files':len(payload),'peerPinned':True,'syntaxOnly':True,'rustCompiled':False}))
