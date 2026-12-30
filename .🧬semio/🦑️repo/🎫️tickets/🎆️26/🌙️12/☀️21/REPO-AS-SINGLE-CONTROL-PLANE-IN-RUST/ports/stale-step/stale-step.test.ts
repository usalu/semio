import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,resolve}from"node:path";

const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const{provisionMcpDependenciesV1}=await import(process.env.STALE_STEP_TARGET??join(library,"🎛️commands/🛠️dev/mcp-dependencies.ts")),{noteDependencyProgressV1}=await import(join(library,"⚡️caching/🚀️bootstrap/📦️dependencies/🗒️progress/🟦️.ts"));
const workspace=mkdtempSync(join(tmpdir(),"stale-step-"));
afterAll(()=>rmSync(workspace,{recursive:true,force:true}));
const launcher=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry");
mkdirSync(launcher,{recursive:true});
writeFileSync(join(launcher,"🔣️.json"),JSON.stringify({implementation:{entries:{build:{script:"never-run.ts",prefix:[]}}}}));

for(const[language,stale]of[["en",/No new step for [1-9]\d* s\./u],["de",/Seit [1-9]\d* s kein neuer Schritt\./u]]as const)test(`${language}: a step that stands still says for how long, so its figures are not read as current`,async()=>{
 const told:string[]=[];let time=0;
 await provisionMcpDependenciesV1(workspace,"run",(line:string)=>told.push(line),new AbortController().signal,{SEMIO_LANGUAGE:language},{
  available:()=>false,write:()=>{},now:()=>time+=1000,
  run:async(_command:string,_args:unknown,_cwd:string,_label:string,environment:Record<string,string>)=>{noteDependencyProgressV1("2071 MiB free",environment);await new Promise(done=>setTimeout(done,60));},
 },5);
 const beats=told.filter(line=>line.includes("2071 MiB free"));
 expect(beats[0]).not.toMatch(stale);
 expect(beats.at(-1)).toMatch(stale);
});
