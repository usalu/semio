import {expect,test} from "bun:test";
import {readHostsSummaryLineV1} from "../🟦️.ts";
import {collectHostsFactsV1,type HostsReadersV1} from "../../⌨️command/🟦️.ts";
import {hostsReportV1,hostsTextLinesV1,hostsTextV1} from "../../🟦️.ts";

test("host summary uses the real collected report and retains source refusals in both languages",async()=>{
 const base:HostsReadersV1={store:async()=>"/fleet",scheduler:async()=>undefined,read:async()=>undefined,list:async()=>[]},now=1000;
 for(const language of ["en","de"] as const){
  const facts=await collectHostsFactsV1(base,now),title=hostsTextLinesV1(language,hostsReportV1(facts))[0];
  expect(await readHostsSummaryLineV1("/root",{},language,now,base)).toBe(`${title} ${hostsTextV1(language,"source.failed",{id:"scheduler",error:"no scheduler published"})}`);
  const missing={...base,store:async()=>undefined};
  const line=await readHostsSummaryLineV1("/root",{},language,now,missing);
  expect(line).toContain(hostsTextV1(language,"source.failed",{id:"store",error:hostsTextV1("en","error.store")+"\n"+hostsTextV1("de","error.store")}));
  expect(line).not.toContain("0 workers");
 }
});
