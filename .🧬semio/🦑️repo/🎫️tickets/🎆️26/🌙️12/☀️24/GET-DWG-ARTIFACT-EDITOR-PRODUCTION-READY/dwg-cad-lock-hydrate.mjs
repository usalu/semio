import assert from "node:assert/strict";
import {createHash,randomUUID} from "node:crypto";
import {readFile,writeFile,rename,unlink} from "node:fs/promises";
import {join} from "node:path";
import {parse} from "@iarna/toml";
const live="/Users/ueli/Documents/semio/🌎️hub",frozen="/Users/ueli/.l/3f08/c/5e001d52ae6f/🌎️hub",lock=join(live,"Cargo.lock"),prefix="🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/";
const hash=s=>createHash("sha256").update(s).digest("hex");
function toml(s){const a=Bun.TOML.parse(s),b=parse(s);assert.equal(JSON.stringify(a),JSON.stringify(b));return a;}
const read=async p=>await readFile(p,"utf8");
const [source,base,workspace,oldWorkspace]=await Promise.all([read(lock),read(join(frozen,"Cargo.lock")),read(join(live,"Cargo.toml")),read(join(frozen,"Cargo.toml"))]);
const members=toml(workspace).workspace.members.filter(x=>x.startsWith(prefix)), oldMembers=toml(oldWorkspace).workspace.members.filter(x=>x.startsWith(prefix));
assert.deepEqual(members,oldMembers);assert.equal(members.length,43);
const names=[], witnesses=[];
for(const member of members){const l=join(live,member,"Cargo.toml"),o=join(frozen,member,"Cargo.toml"),[a,b]=await Promise.all([read(l),read(o)]), current=toml(a);assert.deepEqual(current,toml(b));names.push(current.package.name);witnesses.push([l,hash(a)]);}
assert.equal(new Set(names).size,43);
const sections=s=>{const parts=s.split(/(?=^\[\[package\]\]\s*$)/m),head=parts.shift(),rows=parts.map(text=>({text,row:toml(text).package[0]}));return{head,rows};};
const a=sections(source),b=sections(base), target=new Set(names), obsolete=new Set(["semio-hub-stdio-cad-editors","semio-hub-stdio-cad-editors-registration","semio-hub-stdio-cad-viewers","semio-hub-stdio-cad-viewers-registration"]);
const oldRows=b.rows.filter(x=>target.has(x.row.name)&&!x.row.source);assert.equal(oldRows.length,43);assert.equal(new Set(oldRows.map(x=>x.row.name)).size,43);
const selected=a.rows.filter(x=>target.has(x.row.name)&&!x.row.source), stale=a.rows.filter(x=>obsolete.has(x.row.name)&&!x.row.source);assert.equal(selected.length,3);assert.equal(stale.length,4);
const replace=new Set(["semio-hub-stdio-cad",...names.filter(n=>!selected.some(r=>r.row.name===n))]);assert.equal(replace.size,41);
const inserts=oldRows.filter(x=>replace.has(x.row.name)).sort((x,y)=>x.row.name<y.row.name?-1:x.row.name>y.row.name?1:0);assert.equal(inserts.length,41);
const kept=a.rows.filter(x=>!(replace.has(x.row.name)&&!x.row.source)&&!(obsolete.has(x.row.name)&&!x.row.source));
for(const r of inserts)for(const d of r.row.dependencies??[]){const [name,version]=d.split(" ");assert.ok(target.has(name)||kept.some(x=>x.row.name===name&&(!version||x.row.version===version)),"unresolved dependency "+d);}
let i=0,out=a.head;for(const row of kept){while(i<inserts.length&&inserts[i].row.name<row.row.name)out+=inserts[i++].text;out+=row.text;}while(i<inserts.length)out+=inserts[i++].text;
const result=sections(out),parsed=toml(out);assert.equal(parsed.package.length,kept.length+inserts.length);
const nonCad=result.rows.filter(x=>!target.has(x.row.name));assert.deepEqual(nonCad.map(x=>x.text),kept.filter(x=>!target.has(x.row.name)).map(x=>x.text));
for(const expected of oldRows){const hits=result.rows.filter(x=>x.row.name===expected.row.name&&!x.row.source);assert.equal(hits.length,1);assert.deepEqual(hits[0].row,expected.row);}
assert.equal(hash(await read(lock)),hash(source),"live lock changed");assert.equal(hash(await read(join(live,"Cargo.toml"))),hash(workspace),"workspace changed");for(const [path,digest] of witnesses)assert.equal(hash(await read(path)),digest,"manifest changed: "+path);
const tmp=join(live,".cad-lock-"+randomUUID()+".tmp");try{await writeFile(tmp,out,{flag:"wx"});assert.equal(hash(await read(lock)),hash(source),"live lock changed before commit");await rename(tmp,lock);}finally{await unlink(tmp).catch(()=>{});}
console.log(JSON.stringify({restored:inserts.length,removed:stale.length,preservedOtherRecords:nonCad.length,before:hash(source),after:hash(out)}));
