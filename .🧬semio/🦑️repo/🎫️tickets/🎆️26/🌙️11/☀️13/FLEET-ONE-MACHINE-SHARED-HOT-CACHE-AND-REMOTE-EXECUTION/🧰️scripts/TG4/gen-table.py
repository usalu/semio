"""Writes the language-agnostic table of the TG4 flake test (hand-computed expectations). Writes only below the stage."""
import json,os
OUT="/Users/ueli/semio-wave-sp/1205/TG4/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📒️baseline/🧪️tests/🎲️flake/🔣️.json"
assert os.path.realpath(OUT).startswith("/Users/ueli/semio-wave-sp/1205/TG4/")
B=1800000
def c(name,stage,live,verdict,sr,sd,lr,ld,re,rm=1000,b=B):return {"name":name,"stage":stage,"live":live,"roundMilliseconds":rm,"budgetMilliseconds":b,"verdict":verdict,"stageRuns":sr,"stageReds":sd,"liveRuns":lr,"liveReds":ld,"reruns":re}
flake=[
 c("stage red every time and live green every time is caused","RRR","GGG","caused",3,3,3,0,2),
 c("stage RRG and live GRG: the live tree was red once, so the test is flaky and not the stage's","RRG","GRG","live-red",2,2,2,1,1),
 c("live red in the last run is still flaky","RRR","GGR","live-red",3,3,3,1,2),
 c("stage red only once of three with a green live tree has no verdict","RGG","GGG","unverified",3,1,3,0,2),
 c("stage red two of three with a green live tree has no verdict","RRG","GGG","unverified",3,2,3,0,2),
 c("no budget allows no repeat, one run each is too few","RRR","GGG","unverified",1,1,1,0,0,1000,0),
 c("a first round that already eats the budget leaves two runs each, which is enough for caused","RRR","GGG","caused",2,2,2,0,1,1000000),
 c("a cheaper round affords the second repeat","RRR","GGG","caused",3,3,3,0,2,800000),
 c("a repeat without an answer adds no run: two red runs each are enough","RR-","GG-","caused",2,2,2,0,2),
 c("runs that never answer leave one run each, too few","R--","G--","unverified",1,1,1,0,2),
 c("a stage that answers red then green has no verdict","RG-","GG-","unverified",2,1,2,0,2),
 c("a lost stage run in the middle still gives two red runs","R-R","GGG","caused",2,2,3,0,2),
 c("a lost live run in the middle and then red is flaky","RRR","G-R","live-red",3,3,2,1,2),
]
placement=[
 {"name":"a request without a placement is answered by any stored row","request":"any","rows":["fleet","local"],"expected":[True,True]},
 {"name":"a local request is answered only by a local row","request":"local","rows":["fleet","local"],"expected":[False,True]},
 {"name":"a fleet request is answered only by a fleet row","request":"fleet","rows":["fleet","local","fleet"],"expected":[True,False,True]},
]
D=7*86400000
def h(name,obs,age,kc,known,lr,ld):return {"name":name,"observations":obs,"ageMilliseconds":age,"keyChanged":kc,"known":known,"liveRuns":lr,"liveReds":ld}
history=[
 h("a test red once on the live tree is known flaky afterwards",[{"stageRuns":2,"stageReds":2,"liveRuns":2,"liveReds":1}],1000,False,True,2,1),
 h("observations add up while the key is unchanged",[{"stageRuns":3,"stageReds":3,"liveRuns":3,"liveReds":0},{"stageRuns":2,"stageReds":2,"liveRuns":2,"liveReds":1}],1000,False,True,5,1),
 h("a test never red on the live tree is not known",[{"stageRuns":3,"stageReds":3,"liveRuns":3,"liveReds":0}],1000,False,False,0,0),
 h("a changed file forgets the history",[{"stageRuns":2,"stageReds":2,"liveRuns":2,"liveReds":1}],1000,True,False,0,0),
 h("an old observation is forgotten",[{"stageRuns":2,"stageReds":2,"liveRuns":2,"liveReds":1}],D+1,False,False,0,0),
 h("an observation exactly at the maximum age still counts",[{"stageRuns":2,"stageReds":2,"liveRuns":2,"liveReds":1}],D,False,True,2,1),
]
json.dump({"limits":{"runs":3,"minimum":2,"maximumAgeMilliseconds":D},"flake":flake,"placement":placement,"history":history},open(OUT,"w",encoding="utf8"),ensure_ascii=False,indent=1)
print("ok")
