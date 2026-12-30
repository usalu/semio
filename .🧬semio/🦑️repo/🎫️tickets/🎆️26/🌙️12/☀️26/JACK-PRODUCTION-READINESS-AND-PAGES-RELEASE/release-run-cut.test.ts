import { expect,test } from "bun:test";
import { requireReleaseRunCut,releaseRunCutLine,requireContinuationCut,releaseContinuationCutLine,requirePreparationBatchLog } from "./release-run-cut";
import fixture from "./release-run-cut-cases.json";

test("the relay requires exactly one completion tied to the selected native tests",()=>{
 const cut={cancellationRun:fixture.cancel,editorRun:fixture.editor,lockRun:fixture.lock,preparationRun:fixture.wrong,managedRun:fixture.otherLock};
 const line=releaseRunCutLine(cut);
 expect(requireReleaseRunCut("checking\n"+line+"\n",cut)).toEqual(cut);
 expect(()=>requireReleaseRunCut(line+"\n"+line,cut)).toThrow();
 expect(()=>requireReleaseRunCut(line,{...cut,editorRun:fixture.wrong})).toThrow();
 expect(()=>requireReleaseRunCut(line,{...cut,lockRun:fixture.otherLock})).toThrow();
 expect(()=>requireReleaseRunCut("landed",cut)).toThrow();
 expect(()=>requireReleaseRunCut(line,{...cut,managedRun:fixture.current})).toThrow();
 expect(()=>releaseRunCutLine({...cut,cancellationRun:"../foreign"})).toThrow();
});

test("the continuation waits for the full guide, accessibility, transport and exporter batch", () => {
 const preparationRun = fixture.wrong;
 const cut = {landingRun:fixture.current,cancellationRun:fixture.cancel,editorRun:fixture.editor,lockRun:fixture.lock,preparationRun,managedRun:fixture.otherLock};
 const line = releaseContinuationCutLine(cut);
 expect(requireContinuationCut(line,cut)).toEqual(cut);
 expect(() => requireContinuationCut(line,{...cut,preparationRun:fixture.otherLock})).toThrow();
 expect(() => requireContinuationCut(line+"\n"+line,cut)).toThrow();
 const output = (report: unknown) => "Checking merged changes\n" + JSON.stringify(report,null,2) + "\nRun ended";
 const complete = output(fixture.preparationCases[0]!.report);
 expect(requirePreparationBatchLog("{\n  test diagnostic\n}\n"+complete)).toEqual(["mm","nn","mp","r","ne"]);
 expect(() => requirePreparationBatchLog(complete+complete)).toThrow();
 for (const {name,accepted,report} of fixture.preparationCases) {
  const log = output(report);
  if (accepted) expect(requirePreparationBatchLog(log),name).toEqual(["mm","nn","mp","r","ne"]);
  else expect(() => requirePreparationBatchLog(log),name).toThrow();
 }
});

test("the managed source gate binds the whole preparation ID after the last check", async () => {
 const {managedSourceCutLine,requireManagedSourceCut} = await import("./release-run-cut");
 const line = managedSourceCutLine(fixture.wrong);
 expect(requireManagedSourceCut("checks executed\n"+line+"\n",fixture.wrong)).toEqual(fixture.wrong);
 expect(() => requireManagedSourceCut(line,fixture.otherLock)).toThrow();
 expect(() => requireManagedSourceCut(line+"\n"+line,fixture.wrong)).toThrow();
 expect(() => requireManagedSourceCut("checks executed",fixture.wrong)).toThrow();
 expect(() => managedSourceCutLine("../another-run")).toThrow();
});

test("the continuation identifies one completed core successor and its independent baseline", async()=>{
 const { coreSteadyReleaseLineV1, requireCoreSteadyReleaseLinkV1, requireSingleLandedBatchV1 }=await import("./release-run-cut");
 const link={o1Run:fixture.current,producerRun:fixture.otherLock};
 const marker=coreSteadyReleaseLineV1(link);
 const child=(id:string)=>"Run "+id+": output and log are kept on this machine in /owned\nRun "+id+" ended with exit code 0: evidence";
 const log=child(link.o1Run)+"\n"+child(link.producerRun)+"\n"+marker;
 expect(requireCoreSteadyReleaseLinkV1(log)).toEqual(link);
 for(const wrong of [marker, log+"\n"+marker, log.replace("exit code 0","exit code 1"), marker+"\n"+log.split("\n").slice(0,-1).join("\n")]){
  expect(()=>requireCoreSteadyReleaseLinkV1(wrong)).toThrow();
 }
 const report={version:1,status:"landed",landed:["pw"],left:[],results:[{id:"pw",status:"landed",mode:"land",landings:true,rollback:"pw-fixture",entries:[{path:"file",op:"write",base:null,after:"sha"}],unpublished:[]}]};
 expect(requireSingleLandedBatchV1(JSON.stringify(report,null,2),"pw")).toEqual(report.results[0]);
 expect(()=>requireSingleLandedBatchV1(JSON.stringify(report,null,2),"o1")).toThrow();
 expect(()=>requireSingleLandedBatchV1(JSON.stringify({...report,results:[{...report.results[0],unpublished:["file"]}]},null,2),"pw")).toThrow();
});

test("the descriptor follows the exact completed opening-retirement producer",async()=>{
 const {openingRetirementReleaseLineV1,requireOpeningRetirementReleaseLinkV1,coreSteadyReleaseLineV1}=await import("./release-run-cut");
 const link={o1Run:fixture.current,coreRun:fixture.otherLock,producerRun:fixture.cancel};
 const core=coreSteadyReleaseLineV1({o1Run:link.o1Run,producerRun:link.coreRun});
 const marker=openingRetirementReleaseLineV1(link);
 const descriptor="Run "+fixture.editor+": output and log are kept on this machine in /owned";
 const child=(id:string)=>"Run "+id+": output and log are kept on this machine in /owned\nRun "+id+" ended with exit code 0: evidence";
 const log=[child(link.o1Run),child(link.coreRun),core,child(link.producerRun),marker,descriptor].join("\n");
 expect(requireOpeningRetirementReleaseLinkV1(log,fixture.editor)).toEqual(link);
 for(const wrong of [log.replace(marker,""),log+"\n"+marker,log.replace(child(link.producerRun),""),descriptor+"\n"+log.replace(descriptor,""),log.replace(marker,openingRetirementReleaseLineV1({...link,coreRun:fixture.lock}))]){
  expect(()=>requireOpeningRetirementReleaseLinkV1(wrong,fixture.editor)).toThrow();
 }
});
