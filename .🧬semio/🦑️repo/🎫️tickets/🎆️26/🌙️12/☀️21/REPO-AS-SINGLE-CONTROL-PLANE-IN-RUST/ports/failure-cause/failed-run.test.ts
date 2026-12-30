import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,resolve}from"node:path";

const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),target=process.env.FAILED_RUN_TARGET??join(library,"🎛️commands/🛠️dev/mcp-dependencies.ts");
const{provisionMcpDependenciesV1}=await import(target),{noteDependencyProgressV1}=await import(join(library,"⚡️caching/🚀️bootstrap/📦️dependencies/🗒️progress/🟦️.ts"));
const workspace=mkdtempSync(join(tmpdir(),"failed-run-"));
afterAll(()=>rmSync(workspace,{recursive:true,force:true}));
const launcher=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry");
mkdirSync(launcher,{recursive:true});
writeFileSync(join(launcher,"🔣️.json"),JSON.stringify({implementation:{entries:{build:{script:"never-run.ts",prefix:[]}}}}));

test("the run record of a failed install holds its step and the child's last lines, without secrets",async()=>{
 await expect(provisionMcpDependenciesV1(workspace,"run",()=>{},new AbortController().signal,{SEMIO_LANGUAGE:"en"},{
  available:()=>false,write:()=>{},now:()=>0,
  run:async(_command:string,_args:unknown,_cwd:string,_label:string,environment:Record<string,string>,_signal:AbortSignal,observe?:(line:string)=>void)=>{
   noteDependencyProgressV1("Dependency scope 1/6: s.",environment);
   observe?.("resolving token=abc123secret");observe?.("error: lock moved while installing");
   throw Error("dependencies failed (1)");
  },
 })).rejects.toThrow();
 const runs=join(workspace,".cache/f/runs"),output=readFileSync(join(runs,readdirSync(runs)[0]!,"output.log"),"utf8");
 expect(output).toContain("Dependency scope 1/6: s.");
 expect(output).toContain("error: lock moved while installing");
 expect(output).toContain("token=***");
 expect(output).not.toContain("abc123secret");
});
