/** 📦️ External crates the unit tests of note need, computed from the manifests of live-next, and which of them neither the hub lock nor the root lock names: bun fleet-needs.ts. */
import {readFileSync,existsSync} from "node:fs";import {dirname,resolve,join} from "node:path";
const S="/Users/ueli/Documents/semio/.cache/native-mcp/live-next/",T=(p:string)=>(globalThis as any).Bun.TOML.parse(readFileSync(p,"utf8"));
const lock=(p:string)=>T(S+p).package as any[];const N="✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/";
const id=(x:any)=>x.name+" "+x.version,known=new Set([...lock("🌎️hub/Cargo.lock"),...lock("Cargo.lock")].filter(x=>x.source).map(id));
const packs=lock(N+"Cargo.lock"),by=new Map<string,any[]>();for(const p of packs)by.set(p.name,[...(by.get(p.name)??[]),p]);
const pick=(from:any,name:string)=>{const e=(from.dependencies??[]).map((d:string)=>d.split(" ")).filter((d:string[])=>d[0]===name);return e.map((d:string[])=>by.get(name)!.find(p=>!d[1]||p.version===d[1])).filter(Boolean);};
const manifests=new Map<string,string>();const root=T(S+N+"Cargo.toml"),members=root.workspace.members as string[];
const start=members.map(m=>join(S,N,m,"Cargo.toml")).find(m=>existsSync(m)&&T(m).package?.name==="semio-s-artifact-note-note-unit-tests")!;
const wdeps=(mf:string)=>{let d=dirname(mf);for(;;){const f=join(d,"Cargo.toml");if(existsSync(f)&&f!==mf){const t=T(f);if(t.workspace)return{t,d};}const u=dirname(d);if(u===d)return{t:{workspace:{}},d};d=u;}};
const seen=new Set<string>(),ext=new Set<string>(),optional=new Set<string>();const queue:[string,boolean][]=[[start,true]];
const externals=(p:any)=>{const k=id(p);if(seen.has(k))return;seen.add(k);ext.add(k);for(const d of p.dependencies??[]){const[n,v]=d.split(" ");const q=by.get(n)!.find(x=>!v||x.version===v);if(q?.source)externals(q);}};
while(queue.length){const[mf,dev]=queue.pop()!;if(seen.has(mf))continue;seen.add(mf);const t=T(mf),self=by.get(t.package.name)?.[0];if(!self)continue;const w=wdeps(mf);
 const tables=[t,...Object.values(t.target??{})] as any[];for(const tb of tables)for(const kind of["dependencies","build-dependencies",...(dev?["dev-dependencies"]:[])])for(const[key,raw]of Object.entries(tb[kind]??{})as any){
  let d=typeof raw==="string"?{version:raw}:raw,base=dirname(mf);if(d.workspace){const x=w.t.workspace?.dependencies?.[key];d={...(typeof x==="string"?{version:x}:x),...d};base=w.d;}
  const name=d.package??key;if(d.path)queue.push([resolve(base,d.path,"Cargo.toml"),false]);else for(const q of pick(self,name))if(q.source){if(d.optional)optional.add(id(q));externals(q);}}}
const unknown=[...ext].filter(x=>!known.has(x)).sort();console.log("start",start.slice(S.length).slice(-70));console.log("path crates",[...seen].filter(x=>x.endsWith(".toml")).length,"external",ext.size,"unknown to hub and root",unknown.length,unknown.join(", "));console.log("optional ones counted in:",optional.size);
