"""🧱 Writes LT1 stages: each edit is (relative path, base root, old text, new text); base root is the live checkout or a queued stage tree. """
import hashlib,json,os,shutil
R="/Users/ueli/Documents/semio/"
F="🧰️framework/"
LIB=F+"🛍️products/🦑️repo/🔨️modules/📚️library/"
SP="/Users/ueli/semio-wave-sp/"
OUT=SP+"1206/LT1/"
def stage(name,title,edits):
    d=OUT+name
    shutil.rmtree(d,ignore_errors=True)
    os.makedirs(d+"/base");bases={};texts={}
    for rel,root,old,new in edits:
        if rel not in texts:
            data=open((root or R)+rel,encoding="utf-8").read()
            sha=hashlib.sha256(data.encode()).hexdigest()
            open(d+"/base/"+sha,"w",encoding="utf-8").write(data)
            bases[rel]=sha;texts[rel]=data
        assert texts[rel].count(old)==1,(rel,old[:60],texts[rel].count(old))
        texts[rel]=texts[rel].replace(old,new)
    for rel,text in texts.items():
        dst=d+"/tree/"+rel;os.makedirs(os.path.dirname(dst),exist_ok=True)
        open(dst,"w",encoding="utf-8").write(text)
    json.dump({"version":1,"id":"LT1"+name,"lane":"LT1","title":title,"bases":bases,"deletes":[]},open(d+"/stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
    print(name,len(texts))
DN=F+"🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts"
CR=F+"🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts"
stage("a","Death Note Reason Kinds And Prepared Completion Items Typed Without Casts",[
 (DN,None,'(policy.reasonKinds as readonly (readonly [string,string])[]).find(([pattern])=>new RegExp(pattern,"u").test(reason))?.[1]??"other"','policy.reasonKinds.find(row=>new RegExp(row[0],"u").test(reason))?.[1]??"other"'),
 (CR,None,'type Scope=Readonly<{invocation:ScriptInvocation;group:Group;store:Store;members:ReadonlyMap<string,string>;recheck:()=>Promise<void>}>;','type Scope=Readonly<{invocation:ScriptInvocation;group:Group;store:Store;members:ReadonlyMap<string,string>;recheck:()=>Promise<void>}>;\ntype Item=Readonly<{row:Row;target:ReturnType<typeof componentStageTargetV1>;browser:string;bytePath:string;completionPath:string;initial:Awaited<ReturnType<typeof readArtifactBytesV1>>;completion:Completion;intent:Parameters<typeof readRetainedComponentModelV1>[0];model:ReturnType<typeof componentModelRequestV1>}>;'),
 (CR,None,'policy=artifactsStorageSchema.definitions.Protocol.const,items=[];','policy=artifactsStorageSchema.definitions.Protocol.const,items:Item[]=[];'),
])
WD="🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
WARDEN=F+WD+"🛡️warden/🟦️.ts"
WJSON=F+WD+"🛡️warden/🧬️schema/🔣️.json"
PROG=F+WD+"🧪️tests/🧯️progress/🟦️.ts"
stage("b","Warden Ceiling Kind Follows The Compile Budget Kinds And Progress Test Holder Carries Its Start",[
 (WARDEN,SP+"1206/CM2/h/tree/",'kind:"library"|"final";megabytes:number;listed:boolean','kind:CompileBudgetKindV1;megabytes:number;listed:boolean'),
 (WARDEN,SP+"1206/CM2/h/tree/",'runtimeCeilingOfCommandV1,type CompileBudgetPolicyV1}','runtimeCeilingOfCommandV1,type CompileBudgetKindV1,type CompileBudgetPolicyV1}'),
 (WJSON,SP+"1206/CM2/h/tree/",'"enum": [\n            "library",\n            "final"\n          ]','"enum": [\n            "library",\n            "final",\n            "postLink"\n          ]'),
 (WJSON,SP+"1206/CM2/h/tree/",'"final": "final link"','"final": "final link",\n            "postLink": "post-link tool"'),
 (WJSON,SP+"1206/CM2/h/tree/",'"final": "Final-Link"','"final": "Final-Link",\n            "postLink": "Post-Link-Werkzeug"'),
 (PROG,SP+"1206/TC6/TC1p/stage/tree/",'observedMegabytes:row.holder,pid:3,bootAtMs:0}','observedMegabytes:row.holder,pid:3,startMs:1,bootAtMs:0}'),
])
TF=LIB+"🏗️build/🔬️test-file/🟦️.ts"
stage("c","Test File Cargo Or Included Selection Imports Its Return Type",[
 (TF,None,'type TestFileCargoIndexV1,type TestFileEnvironmentV1','type TestFileCargoIndexV1,type TestFileCargoSelectionV1,type TestFileEnvironmentV1'),
])
RS=LIB+"🏗️build/🌐️remote-execution/🗓️scheduler/🧪️tests/🟦️.ts"
stage("d","Remote Scheduler Test Compares A Missing Action Result As Null And Reads Sqlite Positions As Numbers",[
 (RS,None,'toEqual(run.rows.at(-1)?.outcome?.actionResult);','toEqual(run.rows.at(-1)?.outcome?.actionResult??undefined);'),
 (RS,None,'suffix.map(([index])=>index)','suffix.map(([index])=>Number(index))'),
])
