/* Independently check neutral vectors and the actual retained scratch bytes. */
const fs=require('node:fs');
const path=require('node:path');
const crypto=require('node:crypto');
const assert=require('node:assert/strict');
const Ajv=require('ajv');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'bootstrap-custody.schema.json'),'utf8'));
const cases=JSON.parse(fs.readFileSync(path.join(__dirname,'bootstrap-custody-cases.json'),'utf8'));
assert.equal(new Ajv({allErrors:true,strict:false}).compile(schema)(cases),true);
const root=fs.realpathSync(path.join(__dirname,'🗑️generated'));
const result=fs.realpathSync(process.argv[2]);
assert(result.startsWith(root+path.sep));
const actual=JSON.parse(fs.readFileSync(result,'utf8'));
assert.equal(actual.length,cases.length);
const digest=data=>crypto.createHash('sha256').update(data).digest('hex');
const base='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs';
assert.equal(digest(fs.readFileSync(base)),'e10d95f207edf6fa8cd92999e32a2ac01561086c883376de084e1d2bc21047b5');
for(let i=0;i<cases.length;i++){
 const expected=cases[i],row=actual[i],dir=fs.realpathSync(row.root);
 assert(dir.startsWith(root+path.sep));
 for(const key of ['name','mode','outcome','target','pending'])assert.deepEqual(row[key],expected[key],expected.name+' '+key);
 const source=path.join(dir,'source-real'),info=fs.lstatSync(source),bytes=fs.readFileSync(source);
 assert(info.isFile());assert.equal(info.ino,row.sourceInode);assert.equal(info.mode&0o777,0o600);assert.equal(digest(bytes),row.sha256);
 if(row.target==='published'){
  const file=path.join(dir,'target','payload'),installed=fs.lstatSync(file);
  assert(installed.isFile());assert.notEqual(installed.ino,info.ino);assert.equal(installed.mode&0o777,0o755);assert.equal(digest(fs.readFileSync(file)),row.sha256);
 }
 if(row.target==='existing')assert.equal(fs.readFileSync(path.join(dir,'target','keep'),'utf8'),'existing');
 if(row.target==='competitor')assert.equal(fs.readFileSync(path.join(dir,'target','keep'),'utf8'),'competitor');
 if(row.target==='symlink')assert.equal(fs.readlinkSync(path.join(dir,'target')),'source-real');
 if(row.mode==='preexisting-stage')assert.equal(fs.readFileSync(path.join(dir,'pending','keep'),'utf8'),'existing-stage');
 if(row.mode==='stage-collision')assert.equal(fs.readFileSync(path.join(dir,'pending','payload'),'utf8'),'unexpected');
 if(row.mode==='stage-changed')assert.equal(fs.readFileSync(path.join(dir,'pending','payload'),'utf8'),'payload-v1foreign');
 if(row.mode==='stage-swapped'){
  assert.equal(fs.readFileSync(path.join(dir,'pending','keep'),'utf8'),'foreign-stage');
  assert.equal(fs.readFileSync(path.join(dir,'detached','payload'),'utf8'),'payload-v1');
 }
 if(row.mode==='commit-failure')assert.equal(fs.readFileSync(path.join(dir,'pending','payload'),'utf8'),'payload-v1');
}
console.log(JSON.stringify({cases:cases.length,verified:true,independent:'node-crypto-ajv'}));
