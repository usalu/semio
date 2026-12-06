from lib import edit
edit("📒️baseline/🔬️typecheck/🟦️.ts",[
('import {LAND_BASELINE_POLICY_V1,landBaselineLedgerNameV1,','import {LAND_BASELINE_POLICY_V1,landBaselineAgainV1,landBaselineLedgerNameV1,'),
('export type LandTypecheckVerdictV1="unknown"|"new"|"live-red";','export type LandTypecheckVerdictV1="unknown"|"unverified"|"new"|"live-red";\nexport type LandTypecheckOutcomeV1="passed"|"caused"|"unverified";'),
('export type LandTypecheckLiveRowV1=Readonly<{file:string;status:"passed"|"failed"|"unknown";','export type LandTypecheckLiveRowV1=Readonly<{file:string;status:LandBaselineStatusV1;'),
('export type LandTypecheckSplitV1=Readonly<{passed:boolean;lines:readonly string[];warnings:readonly string[];preexisting:readonly string[];refused:readonly string[]}>;',
 'export type LandTypecheckSplitV1=Readonly<{passed:boolean;outcome:LandTypecheckOutcomeV1;lines:readonly string[];warnings:readonly string[];preexisting:readonly string[];refused:readonly string[];unverified:readonly string[]}>;'),
('type MeasureV1=Readonly<{status:"passed"|"failed"|"unknown";diagnostics','type MeasureV1=Readonly<{status:LandBaselineStatusV1;diagnostics'),
('type LandBaselineTypecheckRedV1} from "../🟦️.ts";','type LandBaselineStatusV1,type LandBaselineTypecheckRedV1} from "../🟦️.ts";'),
# classify
("`unknown` when the live tree gave no verdict for the file (`null`), `live-red`","`unverified` when the measurement of the live tree for the file did not complete (`unverified`: an outcome of the host, no evidence against the stage), `unknown` when the live tree can give no verdict for the file (`null`), `live-red`"),
('live:Readonly<Record<string,readonly LandTypecheckKnownV1[]|null>>;roots?:readonly string[]}>):readonly LandTypecheckVerdictV1[]{',
 'live:Readonly<Record<string,readonly LandTypecheckKnownV1[]|null>>;unverified?:readonly string[];roots?:readonly string[]}>):readonly LandTypecheckVerdictV1[]{'),
(' const roots=input.roots??[],left=new Map<string,Map<string,number>>();',' const roots=input.roots??[],left=new Map<string,Map<string,number>>(),open=new Set(input.unverified??[]);'),
('  if(counts===undefined)return "unknown";','  if(counts===undefined)return open.has(row.file)?"unverified":"unknown";'),
# split
("`undefined` when the result cannot be read completely","A diagnostic whose live measurement did not complete is `unverified`: it is never refused as the stage's, never excused, and the outcome is `unverified` when no diagnostic is proven new (`caused` when one is). `undefined` when the result cannot be read completely"),
('live=asked.map(file=>({file,status:"unknown" as const,diagnostics:[],reason:text("typecheck.unknown.incomplete")+": "','live=asked.map(file=>({file,status:"unverified" as const,diagnostics:[],reason:text("typecheck.unknown.incomplete")+": "'),
(',verdicts=landTypecheckClassifyV1({rows:items,live:known,roots});\n const refused:string[]=[],excused=new Map<string,string[]>();',
 ',verdicts=landTypecheckClassifyV1({rows:items,live:known,unverified:asked.filter(file=>live.find(found=>found.file===file)?.status==="unverified"),roots});\n const refused:string[]=[],open:string[]=[],excused=new Map<string,string[]>();'),
('  refused.push(item.render(verdict==="unknown"?text("typecheck.refused.unknown",{reason:live.find(found=>found.file===item.file)?.reason??text("typecheck.unknown.incomplete")}):text("typecheck.refused.new")));',
 '  const reason=live.find(found=>found.file===item.file)?.reason??text("typecheck.unknown.incomplete");\n  if(verdict==="unverified")open.push(item.render(text("typecheck.refused.unverified",{reason})));\n  else refused.push(item.render(verdict==="unknown"?text("typecheck.refused.unknown",{reason}):text("typecheck.refused.new")));'),
(' return {passed:refused.length===0,lines:[...refused,...warnings],warnings,preexisting:[...excused.keys()],refused:[...new Set(items.filter((_,index)=>verdicts[index]!=="live-red").map(item=>item.file))].sort()};',
 ' const outcome:LandTypecheckOutcomeV1=refused.length>0?"caused":open.length>0?"unverified":"passed",files=(wanted:(verdict:LandTypecheckVerdictV1)=>boolean)=>[...new Set(items.filter((_,index)=>wanted(verdicts[index]!)).map(item=>item.file))].sort();\n return {passed:outcome==="passed",outcome,lines:[...refused,...open,...warnings],warnings,preexisting:[...excused.keys()],refused:files(verdict=>verdict==="new"||verdict==="unknown"),unverified:files(verdict=>verdict==="unverified")};'),
# interpret
(' if(parsed===undefined||parsed.rows.length!==parsed.errors||parsed.drifts.length!==parsed.drift||answer.passed!==(parsed.errors+parsed.drift===0))return new Map(files.map(file=>[file,{status:"unknown",diagnostics:[],reason}]));',
 ' if(parsed===undefined||parsed.rows.length!==parsed.errors||parsed.drifts.length!==parsed.drift||answer.passed!==(parsed.errors+parsed.drift===0))return new Map(files.map(file=>[file,{status:"unverified",diagnostics:[],reason}]));'),
# port
("a run that gave no complete result is `unknown`, never cached.","a run that gave no complete result (a timeout, a lost worker, a cut tail) is `unverified`: it is measured once more within the declared budget (`landBaselineAgainV1`), never cached, and never evidence that the stage caused an error; a file the live tree cannot give a verdict for is `unknown`."),
('''   try{for(const [file,row] of interpret(root,missing,await setup.run({root,files:missing,language:request.language,...request.signal?{signal:request.signal}:{}}),request.language,policy))measured.set(file,row);}
   catch(error){
    if(request.signal?.aborted)throw error;
    const reason=landBaselineTextV1(request.language,"unknown.fault",{detail:String((error as Error)?.message??error).slice(0,200)});
    for(const file of missing)measured.set(file,{status:"unknown",diagnostics:[],reason});
   }
   for(const [file,row] of measured){const key=keys.get(file);if(key!==undefined&&row.status!=="unknown")fresh.push({file,key,diagnostics:row.diagnostics,at});}''',
'''   const attempt=async(files:readonly string[]):Promise<ReadonlyMap<string,MeasureV1>>=>{
    try{return interpret(root,files,await setup.run({root,files,language:request.language,...request.signal?{signal:request.signal}:{}}),request.language,policy);}
    catch(error){
     if(request.signal?.aborted)throw error;
     const reason=landBaselineTextV1(request.language,"unknown.fault",{detail:String((error as Error)?.message??error).slice(0,200)});
     return new Map(files.map(file=>[file,{status:"unverified" as const,diagnostics:[],reason}]));
    }
   };
   for(const [file,row] of await landBaselineAgainV1({files:missing,measure:attempt,now,policy,...request.signal?{signal:request.signal}:{},notice:count=>request.notice?.(landBaselineTextV1(request.language,"unverified.again",{count}))}))measured.set(file,row);
   for(const [file,row] of measured){const key=keys.get(file);if(key!==undefined&&(row.status==="passed"||row.status==="failed"))fresh.push({file,key,diagnostics:row.diagnostics,at});}'''),
])
