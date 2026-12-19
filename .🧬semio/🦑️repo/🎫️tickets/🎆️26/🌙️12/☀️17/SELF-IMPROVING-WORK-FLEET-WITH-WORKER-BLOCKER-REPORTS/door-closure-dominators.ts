import{lstatSync}from"node:fs";
import{join}from"node:path";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedImportsV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
const root=process.cwd(),entry=process.argv[2]!;
const captured=await captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(280000),{installed:true}),imports=nxAuthorizerCapturedImportsV1(root,captured);
const size=new Map<string,number>(),edges=new Map<string,string[]>();
for(const row of captured.manifest.sources){size.set(row.path,lstatSync(join(root,row.path)).size);}
for(const[path,map]of imports){const out:string[]=[];for(const target of Object.values(map))if(size.has(target))out.push(target);edges.set(path,out);}
const reach=(skip?:string)=>{const seen=new Set<string>([entry]),stack=[entry];while(stack.length){const at=stack.pop()!;for(const next of edges.get(at)??[])if(next!==skip&&!seen.has(next)){seen.add(next);stack.push(next);}}return seen;};
const all=reach(),total=[...all].reduce((sum,path)=>sum+size.get(path)!,0);
console.log("reachable",all.size,"bytes",total);
const rows:{path:string;own:number;lost:number;count:number}[]=[];
for(const node of all){if(node===entry)continue;const kept=reach(node);let lost=0,count=0;for(const path of all)if(!kept.has(path)){lost+=size.get(path)!;count++;}rows.push({path:node,own:size.get(node)!,lost,count});}
rows.sort((a,b)=>b.lost-a.lost);
for(const row of rows.slice(0,Number(process.argv[3]??40)))console.log(String(row.lost).padStart(9),String(row.count).padStart(5),row.path.split("/").slice(-5).join("/"));

const parents=new Map<string,string[]>();for(const[from,outs]of edges)if(all.has(from))for(const to of outs)(parents.get(to)??parents.set(to,[]).get(to)!).push(from);
const direct=edges.get(entry)??[];console.log("--- entry imports",direct.length);for(const d of direct)console.log("  ",d.split("/").slice(-4).join("/"));
for(const row of rows.slice(0,Number(process.argv[4]??12))){console.log("== ",row.path.split("/").slice(-4).join("/"),"importers:");for(const parent of parents.get(row.path)??[])console.log("     <-",parent.split("/").slice(-5).join("/"));}

const chain=(match:string)=>{const prev=new Map<string,string>([[entry,""]]),queue=[entry];while(queue.length){const at=queue.shift()!;for(const next of edges.get(at)??[])if(!prev.has(next)){prev.set(next,at);queue.push(next);}}
 const target=[...prev.keys()].find(path=>path.includes(match));if(!target){console.log("no",match);return;}const out:string[]=[];for(let at:string|undefined=target;at;at=prev.get(at)||undefined)out.push(at.split("/").slice(-4).join("/")+" ("+size.get(at)+")");console.log("CHAIN",match,"\n   "+out.reverse().join("\n -> "));};
for(const m of(process.argv[5]??"").split(","))if(m)chain(m);
