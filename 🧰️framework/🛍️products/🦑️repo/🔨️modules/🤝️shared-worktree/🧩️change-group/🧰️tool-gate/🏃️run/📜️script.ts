/** 📜️ The tool check of the live tree for the gate, in a process of its own so that it can be cancelled and costs the watcher nothing: `{root, members}` in, `{findings}` out, exit code 2 when it could not run.
 * @see ../../🧰️tool-check/🏃️run/🟦️.ts `runToolCheckV1` */
import {runToolCheckV1} from "../../🧰️tool-check/🏃️run/🟦️.ts";

/** 🚪️ Answers one question from `input` and returns the exit code; importing this file does nothing. */
export async function runToolGateCliV1(args:readonly string[],environment:NodeJS.ProcessEnv,input:()=>Promise<string>=()=>Bun.stdin.text(),write:(line:string)=>void=line=>console.log(line)):Promise<number>{
 try{
  const{root,members}=JSON.parse(await input()) as {root:string;members:string[]};
  const{findings}=await runToolCheckV1({root,language:environment.SEMIO_LANGUAGE==="de"?"de":"en",members});
  write(JSON.stringify({findings:findings.map(row=>({path:row.path,line:row.line,target:row.target,kind:row.kind}))}));
  return 0;
 }catch(error){
  console.error(String((error as Error)?.message??error));
  return 2;
 }
}

if(import.meta.main)process.exitCode=await runToolGateCliV1(process.argv.slice(2),process.env);
