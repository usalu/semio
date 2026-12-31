/** 🧪️ Import and export check of candidate files laid over live, both ways: what a candidate names must be there, and no live importer of a candidate may lose a name. Groups files that name each other. Reads only; writes <plan>.out.json.
 * Usage (from the checkout root): bun m22-now-check.ts <plan.json {sets:{name:{tree,paths}},importers:{importer:[targets]}}> */
import {existsSync,readFileSync,writeFileSync} from "node:fs";import {join} from "node:path";
const L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️missing-half/";
const{missingHalvesV1,referencesV1}=await import(L+"🟦️.ts"),{typescriptFactsV1:slow}=await import(L+"🔌️adapters/🟦️.ts");
const memo=<R>(ask:(p:string,t:string)=>R)=>{const known=new Map<string,[string,R]>();return(p:string,t:string):R=>{const k=known.get(p);if(k&&k[0]===t)return k[1];const r=ask(p,t);known.set(p,[t,r]);return r;};},facts={imports:memo(slow.imports),exports:memo(slow.exports)};
const plan=JSON.parse(readFileSync(process.argv[2]!,"utf8")),root=process.cwd();
const cache=new Map<string,string|undefined>(),read=(f:string)=>{if(!cache.has(f))cache.set(f,existsSync(f)?(()=>{try{return readFileSync(f,"utf8");}catch{return undefined;}})():undefined);return cache.get(f);};
const liveView={text:(p:string)=>read(join(root,p))};
const transpiler={ts:new Bun.Transpiler({loader:"ts"}),tsx:new Bun.Transpiler({loader:"tsx"})};
const baseline=new Map<string,any[]>(),before=(p:string)=>{if(!baseline.has(p))baseline.set(p,missingHalvesV1([p],liveView,facts));return baseline.get(p)!;};
const out:Record<string,any>={};
for(const[name,set]of Object.entries(plan.sets) as[string,any][]){
 const mine=new Set<string>(set.paths),dropped:Record<string,string>={},view={text:(p:string)=>mine.has(p)?read(join(set.tree,p)):liveView.text(p)};
 for(const p of[...mine]){const t=view.text(p);if(t===undefined)continue;try{if(p.endsWith(".json")&&!/tsconfig|jsconfig/u.test(p))JSON.parse(t);else if(p.endsWith(".toml"))Bun.TOML.parse(t);else if(p.endsWith(".tsx"))transpiler.tsx.scan(t);else if(/\.(?:ts|mts|mjs|js)$/u.test(p))transpiler.ts.scan(t);}catch(e){dropped[p]=`does not parse: ${String((e as Error).message).slice(0,80)}`;mine.delete(p);}}
 let checked=0;
 for(let round=1;round<30;round++){
  const extra=Object.entries(plan.importers as Record<string,string[]>).filter(([i,targets])=>!mine.has(i)&&targets.some(t=>mine.has(t))).map(([i])=>i);checked=mine.size+extra.length;
  console.error(name,"round",round,mine.size,"files",extra.length,"live importers",(performance.now()/1000).toFixed(0),"s");
  let changed=false;
  for(const r of missingHalvesV1([...mine,...extra],view,facts)){
   if(before(r.importer).some((b:any)=>b.path===r.path&&b.kind===r.kind&&r.names.every((n:string)=>b.names.includes(n))))continue;
   const why=`${r.kind} ${r.path} ${r.names.slice(0,4).join(",")}`;
   if(mine.has(r.importer)){dropped[r.importer]=why;mine.delete(r.importer);changed=true;continue;}
   const guilty=(plan.importers[r.importer]??[]).filter((t:string)=>mine.has(t)&&(t===r.path||r.path.startsWith(t)));
   for(const t of guilty.length?guilty:(plan.importers[r.importer]??[]).filter((t:string)=>mine.has(t))){dropped[t]=`live importer ${r.importer} would break: ${why}`;mine.delete(t);changed=true;}
  }
  if(!changed)break;
 }
 const parent=new Map<string,string>([...mine].map(p=>[p,p])),top=(p:string):string=>{while(parent.get(p)!==p)p=parent.get(p)!;return p;},refs:Record<string,string[]>={};
 for(const p of mine){const t=view.text(p);if(t===undefined)continue;refs[p]=referencesV1(p,t,view,facts);for(const q of refs[p]!)if(mine.has(q))parent.set(top(p),top(q));}
 const groups=new Map<string,string[]>();for(const p of mine)(groups.get(top(p))??groups.set(top(p),[]).get(top(p))!).push(p);
 out[name]={stay:[...mine],dropped,groups:[...groups.values()],checked};
 console.log(name,set.paths.length,"files,",mine.size,"stay,",Object.keys(dropped).length,"out, checked",checked);
}
writeFileSync(process.argv[2]!+".out.json",JSON.stringify(out,null,1));
