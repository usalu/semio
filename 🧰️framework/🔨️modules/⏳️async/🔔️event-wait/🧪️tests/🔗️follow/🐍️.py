"""🔗️ Oracle of the follow-abort fixture in plain Python: a source signal is a listener set with an aborted flag and a reason, a follow adds one listener that aborts the follower and hands back its removal; prints the outcome of every row as JSON for the comparison with `expected`."""
import json,sys

class Signal:
    def __init__(self):self.aborted=False;self.reason=None;self.listeners=[]
    def abort(self,reason):
        if self.aborted:return
        self.aborted=True;self.reason=reason
        for listener in list(self.listeners):listener()
        self.listeners.clear()

def follow(follower,source):
    if source.aborted:follower.abort(source.reason);return lambda:None
    forward=lambda:follower.abort(source.reason)
    source.listeners.append(forward)
    return lambda:forward in source.listeners and source.listeners.remove(forward)

def play(row):
    source,reason=Signal(),object()
    if row["abortedBefore"]:source.abort(reason)
    last=Signal()
    for _ in range(row["turns"]):
        last=Signal();release=follow(last,source)
        if row["release"]:release()
    if row["abortSource"]:source.abort(reason)
    return {"controllerAborted":last.aborted,"reasonForwarded":last.aborted and last.reason is reason,"listenersLeft":len(source.listeners)}

document=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([{"name":row["name"],"actual":play(row),"expected":row["expected"]} for row in document["rows"]]))
