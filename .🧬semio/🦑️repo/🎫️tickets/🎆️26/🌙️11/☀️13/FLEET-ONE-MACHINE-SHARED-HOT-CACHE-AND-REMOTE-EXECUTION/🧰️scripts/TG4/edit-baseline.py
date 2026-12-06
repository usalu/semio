"""Edits the TG4 stage copy of the baseline module (exact, unique replacements). Writes only the stage tree file."""
import os
P="/Users/ueli/semio-wave-sp/1205/TG4/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📒️baseline/🟦️.ts"
assert os.path.realpath(P).startswith("/Users/ueli/semio-wave-sp/1205/TG4/")
s=open(P,encoding="utf8").read()
def rep(a,b):
    global s
    assert s.count(a)==1,a[:80]
    s=s.replace(a,b)
rep('import schema from "./🧬️schema/🔣️.json" with {type:"json"};','import {landFlakeSettleV1,type LandFlakeSettledV1} from "./🎲️flake/🟦️.ts";\nimport schema from "./🧬️schema/🔣️.json" with {type:"json"};')
rep('export type LandBaselineStatusV1=','export type LandBaselinePlacementV1="fleet"|"local";\nexport type LandBaselineStatusV1=')
rep('export type LandBaselineRequestV1=Readonly<{files:readonly string[];fresh?:readonly string[];language','export type LandBaselineRequestV1=Readonly<{files:readonly string[];fresh?:readonly string[];placement?:LandBaselinePlacementV1;language')
rep('export type LandBaselineHostV1=','export type LandBaselineFlakyV1=FlakeV1;\nexport type LandBaselineFlakeObservationV1=Readonly<{file:string;name:string;stageRuns:number;stageReds:number;liveRuns:number;liveReds:number}>;\nexport type LandBaselineHostV1=')
rep('type RowV1=Readonly<{file:string;key:string;status:"passed"|"failed";names','type FlakeV1=Readonly<{file:string;key:string;name:string;stageRuns:number;stageReds:number;liveRuns:number;liveReds:number;since:number;checkedAt:number}>;\ntype RowV1=Readonly<{file:string;key:string;status:"passed"|"failed";placement:LandBaselinePlacementV1;names')
rep('type LedgerV1=Readonly<{version:1;at:number;reds:readonly RedV1[];typecheck?:readonly TypecheckRedV1[]}>;','type LedgerV1=Readonly<{version:1;at:number;reds:readonly RedV1[];typecheck?:readonly TypecheckRedV1[];flaky?:readonly FlakeV1[]}>;')
rep('type MeasureV1=Readonly<{status:LandBaselineStatusV1;names:readonly string[];reason?:string}>;','type MeasureV1=Readonly<{status:LandBaselineStatusV1;names:readonly string[];reason?:string;placement?:LandBaselinePlacementV1}>;')
rep('const ledger:LedgerV1={version:1,at:now,reds,...previous?.typecheck===undefined?{}:{typecheck:previous.typecheck}};','const ledger:LedgerV1={version:1,at:now,reds,...previous?.typecheck===undefined?{}:{typecheck:previous.typecheck},...previous?.flaky===undefined?{}:{flaky:previous.flaky}};')
# interpret / measure
rep('outcome:Readonly<{passed:boolean;failures:readonly LandTestFailureV1[];notVerified:readonly Readonly<{file:string;missing:string}>[];expired:readonly Readonly<{file:string}>[]}>,language:LandBaselineLanguageV1):Map<string,MeasureV1>{','outcome:Readonly<{passed:boolean;failures:readonly LandTestFailureV1[];notVerified:readonly Readonly<{file:string;missing:string}>[];expired:readonly Readonly<{file:string}>[]}>,language:LandBaselineLanguageV1,placement:LandBaselinePlacementV1):Map<string,MeasureV1>{')
rep('else if(failed!==undefined)found.set(file,{status:"failed",names:[...new Set(failed.names)].sort()});','else if(failed!==undefined)found.set(file,{status:"failed",placement,names:[...new Set(failed.names)].sort()});')
rep('else found.set(file,silent?{status:"unverified",names:[],reason:text("unknown.no-verdict")}:{status:"passed",names:[]});','else found.set(file,silent?{status:"unverified",names:[],reason:text("unknown.no-verdict")}:{status:"passed",placement,names:[]});')
rep('const answer=setup.remote===undefined?undefined:await setup.remote(','const answer=setup.remote===undefined||request.placement==="local"?undefined:await setup.remote(')
rep('notVerified:answer.notVerified??[],expired:[]},request.language);','notVerified:answer.notVerified??[],expired:[]},request.language,"fleet");')
rep('expired:local.expired??[]},request.language);','expired:local.expired??[]},request.language,"local");')
# lookup
rep('policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1,fresh:ReadonlySet<string>=new Set()):Readonly<{keys','policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1,fresh:ReadonlySet<string>=new Set(),placement?:LandBaselinePlacementV1):Readonly<{keys')
rep('known.find(found=>found.file===file&&found.key===key&&at-found.at','known.find(found=>found.file===file&&found.key===key&&(placement===undefined||found.placement===placement)&&at-found.at')
rep('landBaselineLookupV1(root,request.files,at,policy,new Set(request.fresh))','landBaselineLookupV1(root,request.files,at,policy,new Set(request.fresh),request.placement)')
rep('(row.status==="passed"||row.status==="failed")&&storable(row.names,policy))fresh.push({file,key,status:row.status,names:row.names,at});','(row.status==="passed"||row.status==="failed")&&row.placement!==undefined&&storable(row.names,policy))fresh.push({file,key,status:row.status,placement:row.placement,names:row.names,at});')
open(P,"w",encoding="utf8").write(s);print("ok")
