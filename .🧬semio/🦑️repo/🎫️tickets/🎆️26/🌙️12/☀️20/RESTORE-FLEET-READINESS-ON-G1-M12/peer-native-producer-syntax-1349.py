"""🌿 Verify and parse exact composed peer producer inputs in memory."""
from pathlib import Path
import base64,hashlib,json,re,subprocess,tomllib
root=Path(__file__).parent;g=root/'🗑️generated';sources={}
receipts={'authenticated-peer-native-seams-1341.json':'76bb7e62839aa2ec10883efac3e0c719a961ef3179cbeb8a945194ab8c4974e4','authenticated-peer-native-manifests-1346.json':'73c16dd2edc035a01555c7c661f823fdc4c4172365dd832b057a0ccd6552da7b','authenticated-peer-observation-owner-1346.json':'3407fa439cc7b90b7f4a289557a8b44e0a0697f1ba1b994707ab044b0cf82ad9'}
for n,h in receipts.items():
 b=(g/n).read_bytes();assert hashlib.sha256(b).hexdigest()==h
 for x in json.loads(b)['records']:assert x['peerEqualsArchive'];sources[x['path']]=x
base='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/'
for n,oid,sha in [('🩺️why-not-ready/🦀️.rs','e17cc9ea54eedc0499e2ecfe68ca4431efdfe6d0','7b533b03e951008aa6925229203930652e062a431f5e00911ce56220c99cf411'),('⌨️command/🦀️.rs','112e6fa4a8d9d0f7f60763b64dd922526ba4f7a0','1d9e688aac70dd8c21cf2fb9655b99fb9f8c71d0d1d85ec6c1d0a5a298ffdb4e')]:sources[base+n]={'peerSha256':sha,'archivedGitObject':oid,'peerEqualsLocal':False}
sources['🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🦀️.rs']={'peerSha256':'b41a65a7d7afe04ee2da3ca0b9bf8525b2321e908eeb65f9410cc563967e2e6d','archivedGitObject':'7b57f29fa761252922cc3b19f06306b8dc9590b7','peerEqualsLocal':False}
data=(g/'peer-native-producer-composed-1347.patch').read_bytes();assert hashlib.sha256(data).hexdigest()=='e9adf33557afbe3566010146d17d60ddab6b5389311145200a7006580b19c1c4';lines=data.decode().splitlines(keepends=True);i=0;payload=[];manifests=0;files=0
while i<len(lines):
 assert lines[i].startswith('--- a/');name=lines[i][6:].rstrip('\n');i+=1;assert lines[i]=='+++ b/'+name+'\n';i+=1;x=sources[name];oid=x['archivedGitObject']
 if x.get('peerEqualsLocal'):b=Path(name).read_bytes()
 else:
  v=json.loads(subprocess.run(['repo','tools','exec','--light','gh','--','api',f'repos/usalu/semio/git/blobs/{oid}','--jq','{sha,size,encoding,content}'],capture_output=True,check=True,timeout=12).stdout);b=base64.b64decode(v['content']);assert v['size']==len(b) and v['sha']==oid
 assert hashlib.sha256(b).hexdigest()==x['peerSha256'] and hashlib.sha1(f'blob {len(b)}\0'.encode()+b).hexdigest()==oid
 src=b.decode().splitlines(keepends=True);pos=0;out=[]
 while i<len(lines) and lines[i].startswith('@@ '):
  m=re.match(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',lines[i]);assert m;j=int(m.group(1))-1;assert j>=pos;out+=src[pos:j];pos=j;old=new=0;i+=1
  while i<len(lines) and not lines[i].startswith(('@@ ','--- a/')):
   t=lines[i];assert t[0] in ' +-'
   if t[0] in ' -':assert src[pos]==t[1:];pos+=1;old+=1
   if t[0] in ' +':out.append(t[1:]);new+=1
   i+=1
  assert old==int(m.group(2) or 1) and new==int(m.group(4) or 1)
 out+=src[pos:];text=''.join(out);files+=1
 if name.endswith('.rs'):payload.append({'path':name,'text':text,'sha256':hashlib.sha256(text.encode()).hexdigest()})
 else:tomllib.loads(text);manifests+=1
assert files==14 and manifests==5 and len(payload)==9
grammar=g/'rust-0.24.2.wasm';runtime=g/'rust-parser-runtime-02510/tree-sitter.cjs';assert hashlib.sha256(grammar.read_bytes()).hexdigest()=='24c89bd9252255e4aebbcbd7d2d308bd92c86dd95a130fdc80efa49577b8d738'
script="const t=require(process.argv[2]),fs=require('fs'),c=require('crypto');(async()=>{let P=t.Parser||t;await P.init();let p=new P();p.setLanguage(await (t.Language||P.Language).load(process.argv[1]));let bad=n=>typeof n.hasError==='function'?n.hasError():n.hasError;if(!bad(p.parse('fn broken( {').rootNode))throw Error('negative control');for(let x of JSON.parse(fs.readFileSync(0,'utf8'))){if(c.createHash('sha256').update(x.text).digest('hex')!==x.sha256||bad(p.parse(x.text).rootNode))throw Error(x.path);}console.log(JSON.stringify({rustFiles:9,syntax:'passed'}));})().catch(e=>{console.error(e);process.exitCode=1});"
result=subprocess.run(['repo','tools','exec','--light','node','--','-e',script,str(grammar.resolve()),str(runtime.resolve())],input=json.dumps(payload).encode(),timeout=20);assert result.returncode==0
print(json.dumps({'files':files,'manifests':manifests,'exactPreimages':True,'syntaxOnly':True,'rustCompiled':False}))
