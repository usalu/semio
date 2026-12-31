import { readFileSync, existsSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
const base=resolve('🌎️hub');
const parse=p=>Bun.TOML.parse(readFileSync(p,'utf8'));
const root=parse(base+'/Cargo.toml').workspace;
const depNames=new Set(Object.keys(root.dependencies??{}));
const missing=[];const badMembers=[];const members=new Set();
const globs=[];
for(const spec of root.members??[]){
  if(['*','?','['].some(x=>spec.includes(x))){globs.push(spec);for await(const p of new Bun.Glob(spec+'/Cargo.toml').scan({cwd:base,onlyFiles:true}))members.add(p.slice(0,-11));}
  else members.add(spec.endsWith('/') ? spec.slice(0,-1) : spec);
}
function deps(obj,where){for(const [name,value] of Object.entries(obj??{}))if(value&&typeof value==='object'&&value.workspace===true&&!depNames.has(name))missing.push({manifest:where,name});}
for(const member of members){const path=resolve(base,member,'Cargo.toml');if(!existsSync(path)){badMembers.push({member,problem:'missing manifest'});continue;}let m;try{m=parse(path);}catch(e){badMembers.push({member,problem:String(e)});continue;}if(!m.package){badMembers.push({member,problem:'missing package'});continue;}for(const k of ['dependencies','dev-dependencies','build-dependencies'])deps(m[k],member);for(const v of Object.values(m.target??{}))for(const k of ['dependencies','dev-dependencies','build-dependencies'])deps(v[k],member);}
const omitted=[];for await(const path of new Bun.Glob('**/Cargo.toml').scan({cwd:base,onlyFiles:true})){const full=resolve(base,path);let m;try{m=parse(full);}catch{continue;}if(!m.package || m.workspace)continue;let owner;if(m.package.workspace)owner=resolve(dirname(full),m.package.workspace);else{let cursor=dirname(full);while(cursor!==base&&cursor.startsWith(base+'/')){let ancestor=resolve(cursor,'Cargo.toml');if(ancestor!==full&&existsSync(ancestor)){try{if(parse(ancestor).workspace){owner=cursor;break;}}catch{}}cursor=dirname(cursor);}owner??=base;}if(owner!==base)continue;const member=path.slice(0,-11);if(!members.has(member))omitted.push({member,name:m.package.name});}
console.log(JSON.stringify({members:members.size,globs,missing,badMembers,omitted},null,2));
