/** 🩻️ Cheap completeness check of sorted unsent work laid over live: JSON and TOML parse, scripts parse, every named file and export is there. A file with a finding is taken out, and then everything that needs it, until nothing is found; prints what stays, in groups that name each other. Reads live, writes `<folder>/keep.json` only.
 * Usage: bun overlay-halves.ts <folder with tree/> [paths left out by pattern] (from the checkout root) */
import {existsSync,readdirSync,readFileSync,writeFileSync} from "node:fs";import {join} from "node:path";
const L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️missing-half/";
const{missingHalvesV1,referencesV1}=await import(L+"🟦️.ts"),{typescriptFactsV1:slow}=await import(L+"🔌️adapters/🟦️.ts");
const memo=<R>(ask:(p:string,t:string)=>R)=>{const known=new Map<string,[string,R]>();return(p:string,t:string):R=>{const k=known.get(p);if(k&&k[0]===t)return k[1];const r=ask(p,t);known.set(p,[t,r]);return r;};},facts={imports:memo(slow.imports),exports:memo(slow.exports)};
const live=new Map<string,string|undefined>(),liveView={text:(p:string)=>{if(!live.has(p))live.set(p,existsSync(join(process.cwd(),p))?read(join(process.cwd(),p)):undefined);return live.get(p);}};
const F=process.argv[2]!,out=new RegExp(process.argv[3]??"^$","u"),root=process.cwd(),mine=new Set<string>(),dropped=new Map<string,string>();
const walk=(d:string):void=>{for(const e of readdirSync(join(F,"tree",d),{withFileTypes:true})){const p=d?`${d}/${e.name}`:e.name;if(e.isDirectory())walk(p);else if(!out.test(p))mine.add(p);}};walk("");
const total=mine.size,cache=new Map<string,string|undefined>(),read=(f:string)=>{try{return readFileSync(f,"utf8");}catch{return undefined;}};
const view={text:(p:string)=>{if(mine.has(p)){const k=`+${p}`;if(!cache.has(k))cache.set(k,read(join(F,"tree",p)));return cache.get(k);}if(!cache.has(p))cache.set(p,existsSync(join(root,p))?read(join(root,p)):undefined);return cache.get(p);}};
const transpiler={ts:new Bun.Transpiler({loader:"ts"}),tsx:new Bun.Transpiler({loader:"tsx"})};
for(const p of[...mine]){const t=view.text(p)!;try{if(p.endsWith(".json"))JSON.parse(t);else if(p.endsWith(".toml"))Bun.TOML.parse(t);else if(/\.tsx$/u.test(p))transpiler.tsx.scan(t);else if(/\.(?:ts|mts|mjs|js)$/u.test(p))transpiler.ts.scan(t);}catch(e){dropped.set(p,`does not parse: ${String((e as Error).message).slice(0,80)}`);mine.delete(p);}}
for(let round=1;;round++){console.error("round",round,mine.size,((performance.now())/1000).toFixed(0),"s");
 const found=missingHalvesV1([...mine],view,facts);if(found.length===0)break;
 for(const r of found){const before=missingHalvesV1([r.importer],liveView,facts);
  if(before.some((b:any)=>b.path===r.path&&b.kind===r.kind&&r.names.every((n:string)=>b.names.includes(n))))continue;
  dropped.set(r.importer,`${r.kind} ${r.path.slice(-90)} ${r.names.slice(0,4).join(",")}`);mine.delete(r.importer);}
 if(found.every((r:any)=>mine.has(r.importer)))break;
}
const parent=new Map<string,string>([...mine].map(p=>[p,p])),top=(p:string):string=>{while(parent.get(p)!==p)p=parent.get(p)!;return p;};
for(const p of mine)for(const q of referencesV1(p,view.text(p)!,view,facts))if(mine.has(q))parent.set(top(p),top(q));
const groups=new Map<string,string[]>();for(const p of mine)(groups.get(top(p))??groups.set(top(p),[]).get(top(p))!).push(p);
const G=[...groups.values()].sort((a,b)=>b.length-a.length);
writeFileSync(join(F,"keep.json"),JSON.stringify({groups:G,dropped:Object.fromEntries(dropped)},null,1));
console.log(total,"files,",mine.size,"stay in",G.length,"groups,",dropped.size,"left out");for(const[p,w]of dropped)console.log("  OUT",p.slice(-90),"|",w);console.log(G.slice(0,12).map(g=>`${g.length}: ${g[0]!.slice(-80)}`).join("\n"));
