import {readRustSourceClosureV1,rustSourceCountsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFileSync,existsSync,readdirSync,statSync,writeFileSync} from "node:fs";
import {join,dirname,resolve,relative} from "node:path";
import {execFileSync} from "node:child_process";
const LIVE="/Users/ueli/Documents/semio",OV=process.env.HOME+"/.frz/features1223-r1",BIM="✏️s/🔌️plugins/🏙️bim";
const ph=(p:string)=>relative(LIVE,p).startsWith(BIM)?join(OV,relative(LIVE,p)):p;
const isFile=(p:string)=>existsSync(ph(p))&&statSync(ph(p)).isFile();
const read=(p:string)=>readFileSync(ph(p),"utf8");
const walk=(d:string,out:string[])=>{for(const e of readdirSync(ph(d),{withFileTypes:true})){const p=join(d,e.name);if(e.isDirectory()){if(!["target","node_modules"].includes(e.name))walk(p,out)}else out.push(p)}return out};
const cache=new Map<string,any>(),toml=(m:string)=>{if(!cache.has(m))cache.set(m,Bun.TOML.parse(read(m)));return cache.get(m)};
const files=walk(join(LIVE,BIM),[]);
const WS=join(LIVE,BIM,"🗿️artifacts/🏢️model/Cargo.toml"),ws=toml(WS).workspace;
const problems:string[]=[];const bad=(k:string,s:string)=>problems.push(k+"\t"+s);
const short=(p:string)=>relative(join(LIVE,BIM),p);
for(const f of files){if(/\.(rs|toml|ts|json|graphql|proto|sql|semio|md)$/.test(f)){if(/^(<<<<<<< |>>>>>>> |\|\|\|\|\|\|\| )|^=======$/m.test(read(f))&&!f.endsWith(".md"))bad("marker",short(f))}}
const crates=new Map<string,any>();
for(const m of files.filter(f=>f.endsWith("/Cargo.toml"))){const t=toml(m);if(t.package?.name){if(crates.has(t.package.name))bad("dupname",t.package.name);crates.set(t.package.name,{m,t,dir:dirname(m)})}}
const depTables=(t:any)=>{const out:[string,string,any][]=[];for(const k of ["dependencies","dev-dependencies","build-dependencies"]){for(const [n,v] of Object.entries(t[k]??{}))out.push([k,n,v]);for(const tg of Object.values(t.target??{}) as any[])for(const [n,v] of Object.entries(tg[k]??{}))out.push([k,n,v])}return out};
const resolveDep=(dir:string,name:string,v:any)=>{let spec=typeof v==="string"?{version:v}:v,base=dir;if(spec.workspace){const w=ws.dependencies[name];if(!w){return {err:"not in workspace.dependencies"}}spec={...(typeof w==="string"?{version:w}:w),features:[...(w.features??[]),...(spec.features??[])],optional:spec.optional};base=dirname(WS)}
 if(!spec.path)return {spec};const tm=resolve(base,spec.path,"Cargo.toml");if(!isFile(tm))return {err:"path "+spec.path+" missing"};return {spec,tm}};
for(const [name,c] of crates){c.deps=new Map();
 for(const [kind,n,v] of depTables(c.t)){const r=resolveDep(c.dir,n,v);if(r.err){bad("dep",`${short(c.m)}: ${n}: ${r.err}`);continue}
  if(r.tm){const tt=toml(r.tm),pn=r.spec.package??n;if(tt.package?.name!==pn)bad("depname",`${short(c.m)}: ${n} -> ${tt.package?.name}`);
   for(const ft of r.spec.features??[])if(!(ft in (tt.features??{}))&&!depTables(tt).some(d=>d[1]===ft&&d[2].optional))bad("depfeature",`${short(c.m)}: ${n}/${ft}`)}
  const tm=r.tm?toml(r.tm):undefined;const ln=(r.spec.package?n:(tm?.lib?.name??n)).replace(/-/g,"_");
  const prev=c.deps.get(ln);c.deps.set(ln,{kind:prev&&prev.kind==="dependencies"?"dependencies":kind,pkg:r.spec.package??n,tm:r.tm,key:n,optional:r.spec.optional})}
 for(const [fn,list] of Object.entries(c.t.features??{}) as any)for(const x of list){const [a,b]=x.split("/");if(b){const d=[...c.deps.values()].find((d:any)=>d.key===a.replace("?",""));if(!d)bad("feature",`${short(c.m)}: ${fn}: ${x} no dep`);else if(d.tm&&!(b in (toml(d.tm).features??{})))bad("feature",`${short(c.m)}: ${fn}: ${x} no feature`)}else if(x.startsWith("dep:")){if(![...c.deps.values()].some((d:any)=>d.key===x.slice(4)))bad("feature",`${short(c.m)}: ${fn}: ${x}`)}else if(!(x in c.t.features)&&![...c.deps.values()].some((d:any)=>d.key===x&&d.optional))bad("feature",`${short(c.m)}: ${fn}: ${x} unknown`)}}
const members=new Set(ws.members.map((x:string)=>join(dirname(WS),x,"Cargo.toml")));
for(const x of members)if(!isFile(x as string))bad("member-missing",short(x as string));
for(const [n,c] of crates)if(!members.has(c.m)&&c.m!==WS)bad("not-member",n+" "+short(c.m));
if(crates.get(toml(WS).package?.name)) {}
const script=read(join(LIVE,BIM,"🗿️artifacts/🏢️model/📦️packages/🦀️rust/📜️script.ts"));
const listed=[...script.match(/packages: \[(.*?)\]/)![1]!.matchAll(/"([^"]+)"/g)].map(m=>m[1]!);
for(const n of crates.keys())if(!listed.includes(n))bad("not-in-script",n);
for(const n of listed)if(!crates.has(n))bad("script-unknown",n);
if(new Set(listed).size!==listed.length)bad("script-dup","");
const state=new Map<string,number>(),stack:string[]=[];
const dfs=(n:string)=>{if(state.get(n)===2)return;if(state.get(n)===1){bad("cycle",[...stack.slice(stack.indexOf(n)),n].join(" > "));return}state.set(n,1);stack.push(n);for(const d of crates.get(n).deps.values())if(d.kind!=="dev-dependencies"&&crates.has(d.pkg))dfs(d.pkg);stack.pop();state.set(n,2)};
for(const n of crates.keys())dfs(n);
const RUSTUP=["run","nightly-2026-07-20","rustc","--print","cfg","--target","wasm32-wasip2"];
const cfg0=execFileSync("rustup",RUSTUP).toString().trim().split("\n").map(l=>l.replace(/="(.*)"$/,"=$1"));
const expand=(t:any,seeds:string[])=>{const out=new Set<string>(),go=(f:string)=>{if(out.has(f)||!(f in (t.features??{})))return;out.add(f);for(const x of t.features[f])go(x)};seeds.forEach(go);return [...out].map(f=>"feature="+f)};
const strip=(s:string)=>s.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\/|b?r(#*)"[\s\S]*?"\1|"(?:\\[\s\S]|[^"\\])*"|'(?:\\.|[^'\\])'/g," ");
const sizes:string[]=[],reached=new Set<string>();
for(const [name,c] of [...crates].sort()){const entry=resolve(c.dir,c.t.lib?.path??"src/lib.rs");if(!isFile(entry)){bad("lib",name);continue}
 const all=Object.keys(c.t.features??{}).filter(f=>!/^component/.test(f));const used=new Map<string,string>();const row=[name];
 for(const [label,cfg] of [["default",[...cfg0,...expand(c.t,["default"])]],["testkit",[...cfg0,...expand(c.t,all)]],["test",[...cfg0,"test",...expand(c.t,all)]]] as const){
  try{const inputs=await readRustSourceClosureV1([entry],LIVE,cfg as string[],async q=>isFile(q)?new Uint8Array(readFileSync(ph(q))):null,{manifestDirectory:c.dir,generated:()=>undefined,compilerGenerated:()=>{}});
   const n=rustSourceCountsV1(inputs);row.push(`${label} B=${n.bytes} F=${n.files} L=${n.lines}${n.bytes>262144||n.files>32||n.lines>4000?" OVER":""}`);
   for(const i of inputs){const p=resolve(LIVE,i.path);reached.add(p);if((i as any).kind==="source"&&p.endsWith(".rs")&&!used.has(p))used.set(p,label)}
  }catch(e){bad("closure",`${name} ${label}: ${String((e as Error).message).slice(0,300)}`)}}
 sizes.push(row.join(" | "));
 const own=name.replace(/-/g,"_");
 for(const [p,label] of used){const s=strip(read(p));
  const alias=new Set([...s.matchAll(/extern\s+crate\s+\w+\s+as\s+(\w+)/g)].map(m=>m[1]!));
  for(const m of s.matchAll(/(?<![\w:$])(?:::)?\b(semio_\w+)(?=\s*::)|extern\s+crate\s+(semio_\w+)|\buse\s+(semio_\w+)/g)){const r=(m[1]??m[2]??m[3])!;if(r===own||r===(c.t.lib?.name)||alias.has(r))continue;const d=c.deps.get(r);if(!d)bad("undeclared",`${name}: ${r} (${label}) ${short(p)}`);else if(d.kind==="dev-dependencies"&&label!=="test")bad("devonly",`${name}: ${r} (${label}) ${short(p)}`)}}}
writeFileSync(join(import.meta.dir,"integrity-1223-sizes.log"),sizes.join("\n"));
const rs=files.filter(f=>f.endsWith(".rs"));
for(let i=0;i<rs.length;i+=1){}
console.log([...new Set(problems)].join("\n"));console.log("crates",crates.size,"rs",rs.length,"over",sizes.filter(s=>s.includes("OVER")).length);
console.log(sizes.filter(s=>s.includes("OVER")).join("\n"));
