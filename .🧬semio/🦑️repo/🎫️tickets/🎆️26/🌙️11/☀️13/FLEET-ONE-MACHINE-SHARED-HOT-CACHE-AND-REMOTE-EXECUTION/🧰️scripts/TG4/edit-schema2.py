import json,os,re
P="/Users/ueli/semio-wave-sp/1205/TG4/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📒️baseline/🧬️schema/🔣️.json"
assert os.path.realpath(P).startswith("/Users/ueli/semio-wave-sp/1205/TG4/")
s=open(P,encoding="utf8").read()
def rep(a,b):
    global s
    assert s.count(a)==1,a
    s=s.replace(a,b)
rep('[confirmed: red in {stageReds} of {stageRuns} run(s) with the stage and green in all {liveRuns} run(s) on the live tree]','[confirmed by repeating on both sides, red every time with the stage and green every time on the live tree: {names}]')
rep('[bestätigt: rot in {stageReds} von {stageRuns} Lauf/Läufen mit der Stage und grün in allen {liveRuns} Lauf/Läufen auf dem Live-Baum]','[durch Wiederholen auf beiden Seiten bestätigt, mit der Stage jedes Mal rot und auf dem Live-Baum jedes Mal grün: {names}]')
rep('[no verdict on the test(s) {names}: red in {stageReds} of {stageRuns} run(s) with the stage and in {liveReds} of {liveRuns} run(s) on the live tree, too few runs or a stage that is red only sometimes: this is not','[no verdict on {names}: too few runs, or a stage that is red only sometimes: this is not')
rep('[kein Urteil über den/die Test(s) {names}: rot in {stageReds} von {stageRuns} Lauf/Läufen mit der Stage und in {liveReds} von {liveRuns} Lauf/Läufen auf dem Live-Baum, zu wenige Läufe oder eine nur manchmal rote Stage: das ist','[kein Urteil über {names}: zu wenige Läufe oder eine nur manchmal rote Stage: das ist')
rep('        "progress.run":','        "flake.counts": {"en": "{name} (with the stage red {stageReds} of {stageRuns}, on the live tree red {liveReds} of {liveRuns})", "de": "{name} (mit der Stage rot {stageReds} von {stageRuns}, auf dem Live-Baum rot {liveReds} von {liveRuns})"},\n        "progress.run":')
open(P,"w",encoding="utf8").write(s);json.loads(s);print("ok")
