/** 📜️ `bun 📜️script.ts [--root <dir>] [--from <stage>]... [--json] (--live | <path>...)`: the tool check of given files, or of everything the last good tools no longer match, on live below the stages in order. It prints, exits 1 on findings of its own and 2 when it could not run; it reports nowhere.
 * @see ./🏃️run/🟦️.ts */
import {TOOL_CHECK_POLICY_V1,toolFoldV1,toolTextV1,toolVerdictV1} from "./🟦️.ts";
import {runToolCheckV1,ToolNotRunV1} from "./🏃️run/🟦️.ts";

/** ▶️ One run of the verb; `write` receives the lines. */
export async function runToolCheckCliV1(args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void):Promise<number>{
 const flags=new Map<string,string>(),stages:string[]=[],paths:string[]=[];
 for(let index=0;index<args.length;index++){
  const word=args[index]!;
  if(word==="--live"||word==="--json")flags.set(word,"");
  else if(word==="--from")stages.push(args[++index]??"");
  else if(word==="--root"||word==="--language")flags.set(word,args[++index]??"");
  else if(word.startsWith("--language="))flags.set("--language",word.slice(11));
  else paths.push(word);
 }
 const language=[flags.get("--language"),environment.SEMIO_LANGUAGE,environment.LC_ALL,environment.LC_MESSAGES,environment.LANG].map(value=>value?.slice(0,2)).find(value=>value==="en"||value==="de") as "en"|"de"|undefined;
 if(language===undefined){write("--language=en|de / SEMIO_LANGUAGE");return 2;}
 if(paths.some(word=>word.startsWith("--"))){write(toolTextV1("usage",language));return 2;}
 const stop=new AbortController(),abort=():void=>stop.abort();
 process.once("SIGINT",abort);process.once("SIGTERM",abort);
 try{
  const report=await runToolCheckV1({root:flags.get("--root")??process.cwd(),language,stage:stages,signal:stop.signal,...flags.has("--live")?{live:true}:{},...paths.length?{members:paths}:{}});
  const verdict=toolVerdictV1(report.counted),{findings,seconds}=report;
  if(flags.has("--json"))write(JSON.stringify({version:1,verdict:verdict.kind,counted:report.counted,members:report.members,examined:report.examined.length,seconds,findings}));
  else{
   const ordered=stages.length?[...findings].sort((left,right)=>Number(left.alreadyOnLive)-Number(right.alreadyOnLive)):findings;
   for(const {head:row,behind} of toolFoldV1(ordered).slice(0,TOOL_CHECK_POLICY_V1.shownFindings)){
    const marks=[row.importerGiven?"importerGiven":"",row.targetGiven?"targetGiven":"",stages.length&&row.alreadyOnLive?"alreadyOnLive":"",row.sender?`${row.sender.origin} ${new Date(row.sender.atMs).toISOString()}`:""].filter(Boolean).join(", ");
    write(`${row.kind} ${row.path}:${row.line}${row.target===null?"":" -> "+row.target}${marks===""?"":" ["+marks+"]"}\n  ${row.reason.replace(/\s+/gu," ").slice(0,300)}`);
    if(row.chain.length>1)write("  "+toolTextV1("chain",language,{chain:row.chain.join(" → ")}));
    if(behind)write("  "+toolTextV1("behind",language,{count:behind}));
   }
   write(toolTextV1(verdict.kind==="passed"&&!report.examined.length&&report.members?"outside":verdict.reason,language,{findings:report.counted,files:report.examined.length,members:report.members,seconds}));
  }
  return verdict.kind==="passed"?0:1;
 }catch(error){
  write(error instanceof ToolNotRunV1?error.message:toolTextV1("notRun",language,{reason:String((error as Error)?.message??error).slice(0,300)}));
  return 2;
 }finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
}

if(import.meta.main)process.exitCode=await runToolCheckCliV1(process.argv.slice(2),process.env,line=>console.log(line));
