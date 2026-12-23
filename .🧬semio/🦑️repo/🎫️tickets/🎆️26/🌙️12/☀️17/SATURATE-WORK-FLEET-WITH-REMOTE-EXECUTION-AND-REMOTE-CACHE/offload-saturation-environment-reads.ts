import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
const root=process.cwd(),library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const {importSpecifiersOfTextV1,resolveRelativeSpecifierV1}=await import(join(root,library,"🏗️build/🔁️verdict-reuse/🟦️.ts"));
const tests=[...new Bun.Glob("**/🧪️tests/**/🟦️.ts").scanSync({cwd:join(root,library)})].filter(path=>!path.includes("node_modules")&&!path.includes("🧫️fixtures")).sort().filter((_,index)=>index%Number(process.argv[2]??1)===0);
const direct=new Map<string,Set<string>>(),injected=new Map<string,Set<string>>(),dynamic=new Set<string>(),text=new Map<string,string>();
const read=(path:string)=>text.get(path)??text.set(path,(()=>{try{return readFileSync(path,"utf8");}catch{return "";}})()).get(path)!;
const edges=new Map<string,string[]>();
const edgesOf=(file:string)=>edges.get(file)??edges.set(file,(importSpecifiersOfTextV1(read(file)) as string[]).filter(specifier=>specifier.startsWith(".")).flatMap(specifier=>resolveRelativeSpecifierV1(join(file,".."),specifier)??[])).get(file)!;
const closureOf=(file:string)=>{const seen=new Set([file]);for(const next of seen)for(const edge of edgesOf(next))seen.add(edge);return seen;};
process.stderr.write("tests "+tests.length+"\n");
let eligible=0;
for(const test of tests){
 const closure=closureOf(join(root,library,test));eligible++;if(eligible%25===0)process.stderr.write(eligible+" tests, "+edges.size+" files\n");
 for(const file of closure){
  const source=read(file),note=(map:Map<string,Set<string>>,name:string)=>(map.get(name)??map.set(name,new Set()).get(name)!).add(test);
  for(const match of source.matchAll(/(?:process|Bun)\.env(?:\.([A-Za-z_][A-Za-z0-9_]*)|\[\s*["']([^"']+)["']\s*\])/gu))note(direct,match[1]??match[2]!);
  for(const match of source.matchAll(/\b(?:environment|env)(?:\??\.|\[\s*["'])((?:SEMIO|CI|NX|BUN|NODE|CARGO|RUST|BAZEL|XDG|HOME|PATH|TMP)[A-Z0-9_]*)\b/gu))note(injected,match[1]!);
  if(/process\.env\[\s*[A-Za-z_]/u.test(source))dynamic.add(relative(root,file));
 }
}
const rows=(map:Map<string,Set<string>>)=>[...map].map(([name,set])=>[name,set.size] as const).sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0]));
console.log(JSON.stringify({testFiles:tests.length,withClosure:eligible,direct:rows(direct),injected:rows(injected),dynamicFiles:[...dynamic].sort()}));
