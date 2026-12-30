import { readFile, mkdir, writeFile, mkdtemp, rm, symlink } from "node:fs/promises";
import { createRequire } from "node:module";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import assert from "node:assert/strict";
import { test } from "node:test";
import { assetPath, makeManifest } from "./offline-manifest.mjs";
const ticket = fileURLToPath(new URL(".",import.meta.url));
const generated = join(ticket,"🗑️generated"), site = join(generated,"out3");
const schema = JSON.parse(await readFile(new URL("./offline-manifest.schema.json",import.meta.url)));
const Ajv = createRequire(import.meta.url)("ajv"), validate = new Ajv({allErrors:true}).compile(schema);
const paths = JSON.parse(await readFile(new URL("./offline-manifest-paths.json",import.meta.url)));
test("neutral path cases reject unsafe references without URL normalization",()=>{
  for(const path of paths.invalid)assert.throws(()=>assetPath(path),path);
  for(const row of paths.valid)assert.equal(assetPath(row.input),row.output);
});
test("out3 schema, exact URLs, streamed digests and generation against Python",async()=>{
  const manifest=await makeManifest(site);
  assert.ok(validate(manifest),JSON.stringify(validate.errors));
  assert.equal(new Set(manifest.assets.map(x=>x.url)).size,manifest.assets.length);
  for(const path of ["/","/index.html"]) assert.ok(manifest.assets.some(x=>x.url===path));
  assert.ok(manifest.assets.some(x=>x.url.includes(".core.wasm.gz.bin")));
  assert.ok(manifest.assets.every(x=>!x.url.endsWith(".d.ts")&&!x.url.includes("sources.json")));
  const inventory = `import sys,json,os,urllib.parse,html.parser
x=json.load(sys.stdin);root=x['root'];got={urllib.parse.unquote(a['url']) for a in x['manifest']['assets']};want={'/','/index.html'}
class P(html.parser.HTMLParser):
 def handle_starttag(self,tag,attrs):
  if tag in ('script','link'):
   for k,v in attrs:
    if k in ('src','href'): want.add('/'+v.removeprefix('./').removeprefix('/'))
P().feed(open(os.path.join(root,'index.html'),encoding='utf8').read())
exts={'.js','.mjs','.wasm','.css','.woff','.woff2','.ttf','.otf','.svg','.bin','.json','.semio'}; excluded={'🧾️receipt.json','🧾️sources.json','🧾️transpile.json'}
for base in ('🧶️bundles','🔌️plugin-modules','renderer-modules','🖼️assets'):
 for path,dirs,files in os.walk(os.path.join(root,base)):
  dirs[:]=[d for d in dirs if d!='interfaces']
  for name in files:
   if name not in excluded and not name.endswith('.d.ts') and os.path.splitext(name)[1] in exts: want.add('/'+os.path.relpath(os.path.join(path,name),root).replace(os.sep,'/'))
assert got==want,(got-want,want-got)
print(len(want))`;
  const listed=spawnSync("python3",["-c",inventory],{input:JSON.stringify({root:site,manifest}),encoding:"utf8",maxBuffer:1024*1024});
  assert.equal(listed.status,0,listed.stderr); assert.equal(Number(listed.stdout.trim()),manifest.assets.length);
  const python=`import sys,json,hashlib,os,urllib.parse\nx=json.load(sys.stdin); root=x['root']; m=x['manifest']\nfor a in m['assets']:\n p='index.html' if a['url']=='/' else urllib.parse.unquote(a['url'][1:]); h=hashlib.sha256(); n=0\n with open(os.path.join(root,p),'rb') as f:\n  while True:\n   b=f.read(1048576)\n   if not b: break\n   n+=len(b);h.update(b)\n assert (n,h.hexdigest())==(a['length'],a['sha256']),p\npayload=json.dumps({'version':1,'assets':m['assets']},ensure_ascii=False,separators=(',',':')).encode();assert hashlib.sha256(payload).hexdigest()==m['generation']\nprint(len(m['assets']))`;
  const result=spawnSync("python3",["-c",python],{input:JSON.stringify({root:site,manifest}),encoding:"utf8",maxBuffer:1024*1024});
  assert.equal(result.status,0,result.stderr); assert.equal(Number(result.stdout.trim()),manifest.assets.length);
  await writeFile(join(generated,"out3-offline-manifest.json"),JSON.stringify(manifest,null,2)+"\n");
  console.log(`out3: ${manifest.assets.length} entries, generation ${manifest.generation}`);
});
test("symlink and external boot reference are refused",async t=>{
  const dir=await mkdtemp(join(generated,"offline-manifest-test-"));
  try {
    for(const root of ["🧶️bundles","🔌️plugin-modules","renderer-modules","🖼️assets"])await mkdir(join(dir,root));
    await writeFile(join(dir,"index.html"),'<script src="https://example.test/x.js"></script>');
    await assert.rejects(makeManifest(dir));
    await writeFile(join(dir,"index.html"),'<script src="/🧶️bundles/x.js"></script>');
    await writeFile(join(dir,"x.js"),"x");
    try { await symlink(join(dir,"x.js"),join(dir,"🧶️bundles/x.js")); }
    catch(e){ if(["EPERM","EACCES","ENOSYS"].includes(e.code)){t.skip(`symlink unavailable: ${e.code}`);return} throw e; }
    await assert.rejects(makeManifest(dir),/symlink/);
  } finally { await rm(dir,{recursive:true,force:true}); }
});
