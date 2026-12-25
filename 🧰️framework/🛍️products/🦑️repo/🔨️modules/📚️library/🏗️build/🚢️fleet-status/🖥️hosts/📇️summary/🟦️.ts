import {collectHostsFactsV1,systemReadersV1,type HostsReadersV1} from "../⌨️command/🟦️.ts";
import {hostsFindingLinesV1,hostsReportV1,hostsTextLinesV1,hostsTextV1,validateHostsReportV1,type HostsLanguageV1} from "../🟦️.ts";

/** 🖥️ Reads the host collector's own concise title and preserves unavailable sources. */
export async function readHostsSummaryLineV1(root:string,environment:NodeJS.ProcessEnv,language:HostsLanguageV1,now:number,readers?:HostsReadersV1):Promise<string>{
 const controller=new AbortController(),timer=setTimeout(()=>controller.abort(),30000);
 try{
  const facts=await collectHostsFactsV1(readers??await systemReadersV1(root,environment,controller.signal),now);
  const failures=facts.sources.filter(source=>!source.ok).map(source=>hostsTextV1(language,"source.failed",{id:source.id,error:source.error??"?"}));
  if(facts.sources.find(source=>source.id==="store")?.ok!==true)return failures.join(" ");
  const report=hostsReportV1(facts),problems=validateHostsReportV1(report);
  if(problems.length)throw Error(hostsTextV1(language,"error.invalid",{details:problems.slice(0,3).join("; ")}));
  return [...hostsFindingLinesV1(language,report),[hostsTextLinesV1(language,report)[0],...failures].join(" ")].join("\n");
 }finally{clearTimeout(timer);}
}
