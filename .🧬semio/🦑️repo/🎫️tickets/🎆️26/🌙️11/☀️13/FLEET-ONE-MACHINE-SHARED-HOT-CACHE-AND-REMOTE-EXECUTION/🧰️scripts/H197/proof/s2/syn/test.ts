import {expect,test} from "bun:test";
import {readdirSync,readFileSync,statSync} from "node:fs";
import {join,dirname} from "node:path";
const root=join(dirname(import.meta.path),"..");
const files:string[]=[];
const walk=(dir:string)=>{for(const name of readdirSync(dir)){const path=join(dir,name);if(statSync(path).isDirectory()){if(name!=="syn")walk(path);}else files.push(path);}};
walk(root);
test("every file of the overlay parses: ts with the bun transpiler, json as json, py with python ast",()=>{
 const bad:string[]=[],skipped:string[]=[];let checked=0;const transpiler=new Bun.Transpiler({loader:"ts"});
 for(const path of files){
  const text=readFileSync(path,"utf8");
  try{
   if(path.endsWith(".ts")){transpiler.transformSync(text);checked++;}
   else if(path.endsWith(".json")){JSON.parse(text);checked++;}
   else if(path.endsWith(".go")){const gofmt=Bun.which("gofmt");if(gofmt===null){skipped.push(path);continue;}const run=Bun.spawnSync([gofmt,"-e",path],{stdout:"pipe",stderr:"pipe"});if(run.exitCode!==0)bad.push(path+": "+String(run.stderr).slice(-300));else checked++;}
   else if(path.endsWith(".py")){const run=Bun.spawnSync(["python3","-I","-c","import ast,sys;ast.parse(open(sys.argv[1],encoding='utf8').read())",path],{stderr:"pipe"});if(run.exitCode!==0)bad.push(path+": "+String(run.stderr).slice(-300));else checked++;}
  }catch(error){bad.push(path+": "+String((error as Error).message).slice(0,300));}
 }
 console.log("H197-SYNTAX checked "+checked+" go-skipped "+skipped.length);
 expect(checked).toBeGreaterThan(10);
 expect(bad).toEqual([]);
});
