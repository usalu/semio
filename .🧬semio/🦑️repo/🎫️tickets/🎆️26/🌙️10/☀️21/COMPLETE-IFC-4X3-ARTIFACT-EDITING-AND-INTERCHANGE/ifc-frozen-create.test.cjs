const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {createHash} = require('node:crypto');
const {spawnSync} = require('node:child_process');
const ticket = __dirname, temp = path.join(ticket, '🗑️generated', 'create-test');
const installer = path.join(ticket, 'ifc-apply-frozen-source.cjs');
const files = ['🧪️prototype/app.ts','🧬️schema/🏗️authoring/wall.ts','🧪️prototype/material-panel.ts','🧪️prototype/material-inspector.ts','🧪️prototype/material-authoring.ts','🧪️prototype/delete-occurrence.ts','🧪️prototype/index.html'];
const extra = '🧪️prototype/slab-opening.ts';
const cut = '🧪️prototype/slab-cut.ts';
const history = '🧪️prototype/draft-history.ts';
const draftStore = '🧪️prototype/draft-store.ts';
const hash = b => createHash('sha256').update(b).digest('hex');
function prepare(create) {
 fs.rmSync(temp,{recursive:true,force:true}); const dir=path.join(temp,'plan'), subset=path.join(temp,'subset');fs.mkdirSync(dir,{recursive:true});fs.mkdirSync(subset,{recursive:true});
 const plan=files.map((file,i)=>{const target=path.join(subset,file);fs.mkdirSync(path.dirname(target),{recursive:true});const old=Buffer.from('old '+i),next=Buffer.from('new '+i);fs.writeFileSync(target,old);fs.writeFileSync(path.join(dir,i+'.original'),old);fs.writeFileSync(path.join(dir,i+'.proposed'),next);return{file:target,from:hash(old),to:hash(next),bytes:next.length};});
 if(create){const next=Buffer.from('new slab');fs.writeFileSync(path.join(dir,'7.proposed'),next);plan.push({file:path.join(subset,extra),op:'create',from:null,to:hash(next),bytes:next.length});}
 if(create==='pair'||create==='cut-only'||create==='draft'||create==='draft-orphan'){if(create==='cut-only')plan.pop();const i=plan.length,next=Buffer.from('new cut');fs.writeFileSync(path.join(dir,i+'.proposed'),next);plan.push({file:path.join(subset,cut),op:'create',from:null,to:hash(next),bytes:next.length});}
 if (create === "draft" || create === "draft-orphan") {
   if (create === "draft") {
     const index = plan.length, target = path.join(subset, draftStore);
     const original = Buffer.from("old draft storage"), replacement = Buffer.from("new draft storage");
     fs.writeFileSync(target, original);
     fs.writeFileSync(path.join(dir, index + ".original"), original);
     fs.writeFileSync(path.join(dir, index + ".proposed"), replacement);
     plan.push({file:target,from:hash(original),to:hash(replacement),bytes:replacement.length});
   }
   const index = plan.length, source = Buffer.from("new draft history");
   fs.writeFileSync(path.join(dir, index + ".proposed"), source);
   plan.push({file:path.join(subset,history),op:"create",from:null,to:hash(source),bytes:source.length});
 }
 const bytes=Buffer.from(JSON.stringify(plan));fs.writeFileSync(path.join(dir,'plan.json'),bytes);return{dir,subset,plan,digest:hash(bytes)};
}
function run(x,...args){return spawnSync('repo',['tools','exec','--light','node','--',installer,x.dir,x.subset,x.digest,...args],{encoding:'utf8'});}
const draft = prepare("draft");
assert.equal(run(draft, "--verify-only").status, 0);
assert.equal(fs.existsSync(path.join(draft.subset, history)), false);
assert.equal(run(draft).status, 0);
assert.equal(fs.readFileSync(path.join(draft.subset, history), "utf8"), "new draft history");
assert.equal(fs.readFileSync(path.join(draft.subset, draftStore), "utf8"), "new draft storage");
const orphan = prepare("draft-orphan");
assert.notEqual(run(orphan).status, 0);
assert.equal(fs.existsSync(path.join(orphan.subset, history)), false);
let pair=prepare('pair');assert.equal(run(pair,'--verify-only').status,0);assert.equal(run(pair).status,0);assert.equal(fs.readFileSync(path.join(pair.subset,extra),'utf8'),'new slab');assert.equal(fs.readFileSync(path.join(pair.subset,cut),'utf8'),'new cut');
fs.writeFileSync(path.join(pair.subset,cut),'later work');
assert.equal(fs.readFileSync(path.join(pair.dir,'8.proposed'),'utf8'),'new cut');
pair=prepare('cut-only');assert.notEqual(run(pair).status,0);assert.equal(fs.existsSync(path.join(pair.subset,cut)),false);
pair=prepare('pair');fs.writeFileSync(path.join(pair.subset,cut),'foreign cut');assert.notEqual(run(pair).status,0);assert.equal(fs.readFileSync(path.join(pair.subset,cut),'utf8'),'foreign cut');assert.equal(fs.existsSync(path.join(pair.subset,extra)),false);
pair=prepare('pair');fs.symlinkSync('absent',path.join(pair.subset,cut));assert.notEqual(run(pair).status,0);assert.ok(fs.lstatSync(path.join(pair.subset,cut)).isSymbolicLink());assert.equal(fs.existsSync(path.join(pair.subset,extra)),false);
pair=prepare('pair');{const hook=path.join(temp,'pair-hook.cjs'), target=path.join(pair.subset,cut);fs.writeFileSync(hook,`const fs=require('node:fs');const link=fs.linkSync;fs.linkSync=(a,b)=>{if(b===${JSON.stringify(target)})fs.writeFileSync(b,'racing worker');return link(a,b);};process.argv=${JSON.stringify(['node',installer,pair.dir,pair.subset,pair.digest])};require(${JSON.stringify(installer)});`);const out=spawnSync('repo',['tools','exec','--light','node','--',hook],{encoding:'utf8'});assert.notEqual(out.status,0);assert.equal(fs.readFileSync(target,'utf8'),'racing worker');assert.equal(fs.existsSync(path.join(pair.subset,extra)),false);}
let x=prepare(true);assert.equal(run(x,'--verify-only').status,0);assert.equal(fs.existsSync(path.join(x.subset,extra)),false);assert.equal(run(x).status,0);assert.equal(fs.readFileSync(path.join(x.subset,extra),'utf8'),'new slab');
x=prepare(true);assert.notEqual(spawnSync('repo',['tools','exec','--light','node','--',installer,x.dir,x.subset],{encoding:'utf8'}).status,0);assert.notEqual(run({...x,digest:'0'.repeat(64)},'--verify-only').status,0);
x=prepare(false);assert.equal(run(x).status,0);assert.equal(fs.existsSync(path.join(x.subset,extra)),false);
x=prepare(true);fs.writeFileSync(path.join(x.subset,extra),'foreign');assert.notEqual(run(x).status,0);assert.equal(fs.readFileSync(path.join(x.subset,extra),'utf8'),'foreign');
x=prepare(true);fs.symlinkSync('absent',path.join(x.subset,extra));assert.notEqual(run(x).status,0);assert.ok(fs.lstatSync(path.join(x.subset,extra)).isSymbolicLink());
for (const foreign of [false,true]) {
 x=prepare(true); const hook=path.join(temp,'hook.cjs'), target=path.join(x.subset,extra);
 fs.writeFileSync(hook,`const fs=require('node:fs');const target=${JSON.stringify(target)};fs.renameSync=()=>{if(!fs.existsSync(target))throw Error('create not ordered first');if(${foreign}){fs.unlinkSync(target);fs.writeFileSync(target,'foreign');}throw Error('injected');};process.argv=${JSON.stringify(['node',installer,x.dir,x.subset,x.digest])};require(${JSON.stringify(installer)});`);
 const result=spawnSync('repo',['tools','exec','--light','node','--',hook],{encoding:'utf8'});assert.notEqual(result.status,0);
 if(foreign)assert.equal(fs.readFileSync(target,'utf8'),'foreign');else assert.equal(fs.existsSync(target),false);
 for(let i=0;i<files.length;i++)assert.equal(fs.readFileSync(path.join(x.subset,files[i]),'utf8'),'old '+i);
}
fs.rmSync(temp,{recursive:true,force:true});console.log('create, verify-only, existing file, symlink, replacement-only and guarded rollback cases passed');
