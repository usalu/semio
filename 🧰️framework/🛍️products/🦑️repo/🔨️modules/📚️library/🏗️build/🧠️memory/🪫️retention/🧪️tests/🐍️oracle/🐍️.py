"""Independent oracle of the retention budget: the idle budget of a host and the cut of a held reservation, from the declared numbers only."""
import json,sys,math
def idle_budget(host,p):
    share=math.floor(host*p["idleShareBasisPoints"]/10000) if host and host>0 else p["idleMaximumMegabytes"]
    return min(p["idleMaximumMegabytes"],max(p["idleMinimumMegabytes"],share))
def recycle_heap(host,p):
    if not host or host<=0:return p["heapMegabytes"]
    return min(p["heapMegabytes"],max(p["minimumHeapMegabytes"],math.floor(host*p["heapShareBasisPoints"]/10000)))
def watch(looks,p):
    state=None;shrinks=0;out=[]
    for look in looks:
        granted,observed,now=look["granted"],look["observed"],look["now"]
        keep=None
        if granted>0 and observed>=0 and shrinks<p["maximumShrinks"] and observed*10000<granted*p["belowBasisPoints"]:
            state={"since":now,"peak":observed} if state is None else {"since":state["since"],"peak":max(state["peak"],observed)}
            if now-state["since"]>=p["afterMilliseconds"]:
                k=max(p["floorMegabytes"],math.ceil(state["peak"]*p["marginBasisPoints"]/10000))
                if granted-k>=p["minimumGivenMegabytes"]:
                    keep=k;state=None
        else:
            state=None
        if keep is not None:shrinks+=1
        out.append(keep)
    return out
if __name__=="__main__":
    data=json.load(sys.stdin)
    print(json.dumps({"idle":[idle_budget(h,data["retention"]) for h in data["hosts"]],"heap":[recycle_heap(h,data["recycle"]) for h in data["hosts"]],"watch":[watch(s,data["retention"]) for s in data["sequences"]]}))
