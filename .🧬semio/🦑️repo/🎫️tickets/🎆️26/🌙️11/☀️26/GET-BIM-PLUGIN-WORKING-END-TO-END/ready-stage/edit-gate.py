import sys
d=sys.argv[1]
def edit(path,pairs):
    t=open(path,encoding="utf8").read()
    for old,new in pairs:
        assert t.count(old)==1,(old[:70],t.count(old))
        t=t.replace(old,new)
    open(path,"w",encoding="utf8").write(t)
NEW='''/** 🛂️ The request as it is recorded once when it queues: a batch request whose process descends from a ready-supervisor stage (`descends`) is recorded as interactive unless its own environment names the class (`explicit`), and no other process ever re-derives the class of a queued request. Pure.
 * @see hostStageAncestryV1 */
export function hostStageRequestV1(request:HostRequestV1,facts:Readonly<{descends:boolean;explicit:"batch"|"interactive"|undefined}>):HostRequestV1{
 return request.priority==="batch"&&facts.explicit===undefined&&facts.descends?Object.freeze({...request,priority:"interactive" as const}):request;
}

'''
edit(d+"/decision-a.ts",[("/** 🛂️ The queue as the gate reads it,",NEW+"/** 🛂️ The queue as the gate reads it,")])
edit(d+"/gate.ts",[
 ("hostEnvironmentPriorityV1,promoteStageWaitersV1,hostStageAncestryV1,","hostEnvironmentPriorityV1,hostStageRequestV1,hostStageAncestryV1,"),
 ("const explicitBatch=hostEnvironmentPriorityV1(environment)===\"batch\",stageDescent=(other:number,start:number|undefined):boolean=>!(explicitBatch&&other===pid)&&(options.descends??descendsFromStageV1)(other,start);\n",""),
 ("inheritedRequest:HostRequestV1=inheritedToken!==undefined&&/^[A-Za-z0-9._:-]{1,128}$/u.test(inheritedToken)?Object.freeze({...request,inherit:inheritedToken}):request,",
  "recorded=hostStageRequestV1(request,{descends:(options.descends??descendsFromStageV1)(pid,holderStartV1(pid).startMs),explicit:hostEnvironmentPriorityV1(environment)}),inheritedRequest:HostRequestV1=inheritedToken!==undefined&&/^[A-Za-z0-9._:-]{1,128}$/u.test(inheritedToken)?Object.freeze({...recorded,inherit:inheritedToken}):recorded,"),
 ("ledger,promoteStageWaitersV1(waiters,stageDescent),at),found","ledger,waiters,at),found"),
 ("reviewed.grants,promoteStageWaitersV1([...waiters,{request,arrivedAtMs:at,pid,...holder===undefined?holderStartV1(pid):{startMs:holder.startMs}}],(other,start)=>!(hostEnvironmentPriorityV1(environment)===\"batch\"&&other===pid)&&(options.descends??descendsFromStageV1)(other,start)),at);",
  "reviewed.grants,[...waiters,{request,arrivedAtMs:at,pid,...holder===undefined?holderStartV1(pid):{startMs:holder.startMs}}],at);"),
])
