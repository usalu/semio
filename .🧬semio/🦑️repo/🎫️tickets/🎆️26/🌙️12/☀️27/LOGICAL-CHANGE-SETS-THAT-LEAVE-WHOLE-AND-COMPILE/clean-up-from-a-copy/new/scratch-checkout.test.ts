import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {landOverlayMarkerV1} from "../../../🚉️land/🪟️overlay/🟦️.ts";
import {cacheCollectionRefusalV1,copyCollectionPlanV1,scratchCheckoutReasonV1,SCRATCH_CHECKOUT_EXIT_V1,throwawayPathV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const own=hostCapacityDirectoryV1({},process.platform,fixture.home);
const factsOf=(row:(typeof fixture.cases)[number])=>({workspace:row.workspace,environment:Object.fromEntries(Object.entries(row.environment).map(([name,value])=>[name,(value as string).replace("{ledger}",own)])),temporary:fixture.temporary,home:fixture.home});

for(const row of fixture.cases)test(row.name,()=>{
 expect(scratchCheckoutReasonV1(factsOf(row))??null).toBe(row.reason as never);
});

test("a checkout that carries the overlay marker is a stage overlay wherever it lies",()=>{
 const folder=mkdtempSync(join(tmpdir(),"overlay-marker-")),facts={workspace:join(folder,"checkout"),environment:{HOME:"/u/person"},temporary:[],home:"/u/person"};
 try{
  mkdirSync(facts.workspace);
  expect([schema.const.overlayMarker,scratchCheckoutReasonV1(facts)]).toEqual([landOverlayMarkerV1,undefined]);
  writeFileSync(join(facts.workspace,landOverlayMarkerV1),"{}");
  expect(scratchCheckoutReasonV1(facts)).toBe("stage-overlay");
 }finally{rmSync(folder,{recursive:true,force:true});}
});

test("what a copy may and may not collect",()=>{
 const facts=factsOf(fixture.cases[1]!);
 const refused=(args:readonly string[])=>cacheCollectionRefusalV1(args,facts,id=>(fixture.areas as Record<string,string>)[id])!==undefined;
 expect(fixture.commands.map(row=>[row.args.join(" "),refused(row.args)])).toEqual(fixture.commands.map(row=>[row.args.join(" "),row.refused]));
});

test("the real checkout collects as before",()=>{
 expect(fixture.commands.filter(row=>cacheCollectionRefusalV1(row.args,factsOf(fixture.cases[0]!),()=>undefined)!==undefined)).toEqual([]);
});

for(const language of["en","de"] as const)test("a copy asked to free room plans a dry run, names the command and ends with the policy code, "+language,()=>{
 const plan=copyCollectionPlanV1(["gc","--reclaim=1024"],factsOf(fixture.cases[1]!),()=>undefined,language);
 expect([plan.args,plan.exitCode,plan.said]).toEqual([["gc","--reclaim=1024","--dry-run"],SCRATCH_CHECKOUT_EXIT_V1,schema.const.planned[language].replace("{reason}",schema.const.reasons["scratch-checkout"][language]).replace("{command}","repo cache gc --reclaim=1024")]);
 expect(copyCollectionPlanV1(["gc","--dry-run"],factsOf(fixture.cases[1]!),()=>undefined,language)).toEqual({args:["gc","--dry-run"]});
});

test("a place counts by where its path really leads",()=>{
 const homes=[0,1].map(()=>realpathSync(mkdtempSync(join(tmpdir(),"checkout-link-")))),[machine,temporary]=homes as [string,string],environment={HOME:fixture.home};
 try{
  const checkout=join(machine,"checkout"),overlay=join(machine,"overlay"),toReal=join(temporary,"real"),toCopy=join(machine,"copy"),inside=join(temporary,"plain");
  for(const folder of[checkout,overlay,inside])mkdirSync(folder);
  writeFileSync(join(overlay,landOverlayMarkerV1),"{}");writeFileSync(join(checkout,"work"),"");
  symlinkSync(checkout,toReal);symlinkSync(overlay,toCopy);
  const reason=(workspace:string)=>scratchCheckoutReasonV1({workspace,environment,temporary:[temporary],home:fixture.home});
  expect(reason(checkout)).toBeUndefined();
  expect(reason(toReal),"the real checkout behind a link").toBeUndefined();
  expect(reason(toCopy),"a copy behind a link").toBe("stage-overlay");
  expect(reason(inside)).toBe("temporary-checkout");
  expect(throwawayPathV1(join(toReal,"work"),[temporary]),"a file of the machine reached through a link in a temporary folder").toBe(false);
  expect(throwawayPathV1(toReal,[temporary]),"the link itself").toBe(true);
  expect(throwawayPathV1(join(inside,"work"),[temporary])).toBe(true);
 }finally{for(const home of homes)rmSync(home,{recursive:true,force:true});}
});
