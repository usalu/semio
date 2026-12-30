// 🔎️ Checks a bun.lock without Nx against the old one, by another way than the script: bun lock-check-nx.mjs <old> <new> <removed.json>
import {readFileSync} from "node:fs";

const [oldPath,newPath,listPath]=process.argv.slice(2),text=path=>readFileSync(path,"utf8"),read=path=>JSON.parse(text(path).replace(/,(\s*[}\]])/gu,"$1"));
const before=read(oldPath),after=read(newPath),listed=JSON.parse(text(listPath)),problems=[],groups=["dependencies","devDependencies","optionalDependencies","peerDependencies"],nx=new Set(["nx","@nx/js","@nxlv/python"]);
const blocks=path=>{const out=new Map(),lines=text(path).split("\n");let key;for(let i=lines.indexOf('  "packages": {')+1;i<lines.length;i++){const open=/^ {4}("(?:[^"\\]|\\.)*"): \[$/u.exec(lines[i]);if(open){key=JSON.parse(open[1]);out.set(key,[]);continue;}if(key!==undefined)if(/^ {4}\],?$/u.test(lines[i]))key=undefined;else out.get(key).push(lines[i]);}return new Map([...out].map(([name,rows])=>[name,rows.join("\n")]));};
const parent=key=>{const cut=/^(.*)\/(@[^/]+\/[^/]+)$/u.exec(key)??/^(.*)\/([^/]+)$/u.exec(key);return cut===null||/^@[^/]+$/u.test(cut[1])?"":cut[1];};
const resolve=(lock,home,name)=>{for(let at=home;;at=parent(at)){const key=at===""?name:at+"/"+name;if(Object.hasOwn(lock.packages,key))return key;if(at==="")return undefined;}};
const names=owner=>groups.flatMap(group=>Object.keys(owner[group]??{}));
/** 🔙️ For every entry who asks for it; an entry is kept when some chain of askers ends at a workspace. */
function askers(lock,skip){
 const asked=new Map(Object.keys(lock.packages).map(key=>[key,new Set()])),workspaceKeys=new Map();
 for(const [key,entry] of Object.entries(lock.packages)){const mark=entry[0].indexOf("@workspace:");if(mark>=0)workspaceKeys.set(entry[0].slice(mark+11),key);else{const info=entry.find(value=>value!==null&&typeof value==="object"&&!Array.isArray(value))??{};for(const name of names(info)){const to=resolve(lock,key,name);if(to!==undefined)asked.get(to).add(key);}}}
 for(const [path,owner] of Object.entries(lock.workspaces)){const home=path===""?"":owner.name;for(const name of names(owner)){if(skip&&nx.has(name))continue;const to=resolve(lock,home,name);if(to===undefined)problems.push("workspace "+owner.name+" does not find "+name);else asked.get(to).add("#root");}}
 return {asked,members:new Set(workspaceKeys.values())};
}
function orphans(lock,skip){
 const {asked,members}=askers(lock,skip),out=[];
 for(const key of asked.keys()){if(members.has(key))continue;const seen=new Set([key]),queue=[key];let held=false;while(queue.length&&!held)for(const by of asked.get(queue.pop())){if(by==="#root"||members.has(by)){held=true;break;}if(!seen.has(by)){seen.add(by);queue.push(by);}}if(!held)out.push(key);}
 return out.sort();
}
const same=(left,right)=>JSON.stringify(left)===JSON.stringify(right),mine=orphans(before,true);
if(!same(mine,[...listed].sort()))problems.push("other set: only here "+mine.filter(key=>!listed.includes(key))+" only there "+listed.filter(key=>!mine.includes(key)));
if(!same(orphans(before,false),[]))problems.push("the old lock already had orphans");
if(!same(orphans(after,false),[]))problems.push("the new lock keeps orphans");
const olds=blocks(oldPath),news=blocks(newPath);
if(olds.size!==Object.keys(before.packages).length||news.size!==Object.keys(after.packages).length)problems.push("blocks not read completely");
for(const [key,body] of news)if(olds.get(key)!==body)problems.push("changed entry "+key);
if(!same([...olds.keys()].filter(key=>!news.has(key)).sort(),mine))problems.push("removed entries differ from the set");
for(const key of news.keys()){const info=before.packages[key].find(value=>value!==null&&typeof value==="object"&&!Array.isArray(value))??{};for(const name of names(info))if(resolve(before,key,name)!==resolve(after,key,name))problems.push(key+" finds another "+name);}
for(const owner of Object.values(after.workspaces)){const home=owner===after.workspaces[""]?"":owner.name;for(const name of names(owner))if(resolve(before,home,name)!==resolve(after,home,name))problems.push(owner.name+" finds another "+name);}
const strip=lock=>JSON.stringify({...lock,packages:0,patchedDependencies:Object.fromEntries(Object.entries(lock.patchedDependencies).filter(([key])=>!key.startsWith("nx@"))),workspaces:Object.entries(lock.workspaces).map(([path,owner])=>[path,Object.entries(owner).map(([group,row])=>[group,typeof row==="object"&&row!==null&&!Array.isArray(row)?Object.entries(row).filter(([name])=>!nx.has(name)):row])])});
if(strip(before)!==strip(after))problems.push("another section changed");
console.log(JSON.stringify({entries:olds.size,removed:mine.length,kept:news.size,problems}));
process.exit(problems.length===0?0:1);
