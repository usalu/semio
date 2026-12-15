"""📝️ Writes the hand-listed shared vectors of ATM (base guard, set verdict, set plan) to atm-vectors.json. The expected verdicts are written by hand here; atm-oracle.py recomputes them independently."""
import json
P={"waitSeconds":60,"abandonSeconds":300,"horizonSeconds":900,"minMembers":2,"maxMembers":4,"maxBytes":100}
def g(name,verdict,op="put",base=None,incoming="S",local=None,applied=None,relation="behind",published=False,staleTree=False):
    return dict(name=name,operation=op,base=base,incoming=incoming,local=local,applied=applied,relation=relation,published=published,staleTree=staleTree,verdict=verdict)
guards=[
 g("the file already holds the incoming content","same",local="S",applied="A",base="A"),
 g("a path that is new to the machine and to the fleet","apply",base=None,relation="same"),
 g("a path new to the machine whose base is a version it never saw","apply",base="B",relation="behind"),
 g("the local file is exactly the base","apply",base="B",local="B",applied="B",relation="same"),
 g("the machine is behind: it holds an earlier version than the base","apply",base="B",local="A",applied="A",relation="behind"),
 g("a blind put with no base over a file the fleet published is a stale writer","stale-base",base=None,local="A",applied="A",relation="ahead"),
 g("a local file that no published version matches is a conflict, never unknown","diverged",base="B",local="X",applied="A",relation="behind",published=False),
 g("a stale writer: the author never saw what the machine holds","stale-base",base="O",local="N",applied="N",relation="ahead"),
 g("a stale writer is judged even if the local bytes are published","stale-base",base="O",local="N",applied="N",relation="ahead",published=True),
 g("a stale tree declaration does not excuse a stale writer","stale-base",base="O",local="N",applied="N",relation="ahead",staleTree=True),
 g("a local edit on the base the author used","diverged",base="A",local="X",applied="A",relation="same"),
 g("a local edit on a base the machine never saw","diverged",base="B",local="X",applied="A",relation="behind"),
 g("the local file is the base though the register says otherwise","apply",base="B",local="B",applied="A",relation="behind"),
 g("an older copy whose bytes the fleet published","apply",base="B",local="P",applied="B",relation="same",published=True),
 g("an unpublished edit is never an older copy","diverged",base="B",local="X",applied="B",relation="same",published=False),
 g("a declared stale tree is set back","set-back",base="B",local="X",applied="B",relation="same",staleTree=True),
 g("a declared stale tree restores a file deleted locally","set-back",base="B",local=None,applied="B",relation="same",staleTree=True),
 g("a local delete of a file the machine applied","local-deleted",base="B",local=None,applied="B",relation="same"),
 g("a delete of the base content","apply",op="delete",base="B",incoming=None,local="B",applied="B",relation="same"),
 g("a delete of a file that is already gone","same",op="delete",base="B",incoming=None,local=None,applied="B",relation="same"),
 g("a delete over a local edit","diverged",op="delete",base="B",incoming=None,local="X",applied="B",relation="same"),
 g("a delete by a stale writer","stale-base",op="delete",base="O",incoming=None,local="N",applied="N",relation="ahead"),
 g("a link over an untouched link","apply",op="link",base="B",local="B",applied="B",relation="same"),
 g("a link over a local edit","diverged",op="link",base="B",local="X",applied="B",relation="same"),
]
def s(name,verdict,size,missing=0,ready=0,conflicts=0,superseded=0,foreign=0,age=0,hlcAge=0,vetoed=False):
    return dict(name=name,size=size,missing=missing,ready=ready,conflicts=conflicts,superseded=superseded,foreign=foreign,ageSeconds=age,hlcAgeSeconds=hlcAge,vetoed=vetoed,verdict=verdict)
sets=[
 s("every member is ready","apply",3,ready=3),
 s("a member is missing, the wait has just begun","wait",3,missing=1,ready=2),
 s("a member is missing at the wait bound","escalate",3,missing=1,ready=2,age=60),
 s("a member is missing below the abandon bound","escalate",3,missing=1,ready=2,age=299),
 s("a member is missing at the abandon bound","abandon",3,missing=1,ready=2,age=300),
 s("a conflict holds the whole set","conflict",3,ready=2,conflicts=1),
 s("a conflict never times out into a half-landed set","conflict",3,ready=2,conflicts=1,age=3600,hlcAge=100),
 s("a conflict with a missing member is still a conflict","conflict",3,missing=1,ready=1,conflicts=1),
 s("a veto holds a complete set","veto",3,ready=3,vetoed=True),
 s("a missing member comes before a veto","wait",3,missing=1,ready=2,vetoed=True),
 s("a member superseded by a newer entry drops out","apply",3,ready=2,superseded=1),
 s("a member of a path that is not shared drops out","apply",3,ready=2,foreign=1),
 s("every member superseded leaves nothing to gate","release",2,superseded=2),
 s("a set older than the horizon is not gated","release",3,missing=2,ready=1,hlcAge=901),
 s("a set at the horizon is still gated","wait",3,missing=1,ready=2,hlcAge=900),
 s("a superseded member is not missing","apply",4,ready=3,superseded=1),
]
def p(name,files,sets_,single):
    return dict(name=name,files=[dict(path=a,bytes=b) for a,b in files],sets=sets_,unmarked=single)
plans=[
 p("one file is never a set",[("a.ts",10)],[],["a.ts"]),
 p("two files form one set",[("b.ts",10),("a.ts",10)],[["a.ts","b.ts"]],[]),
 p("the git and cache realms are never members",[("a.ts",1),(".git/HEAD",1),(".cache/f/x",1),("b.ts",1)],[["a.ts","b.ts"]],[".cache/f/x",".git/HEAD"]),
 p("a batch over maxMembers splits in path order",[("f%d"%i,1) for i in (5,3,1,2,4,6)],[["f1","f2","f3","f4"],["f5","f6"]],[]),
 p("a trailing chunk of one member is unmarked",[("f%d"%i,1) for i in range(1,6)],[["f1","f2","f3","f4"]],["f5"]),
 p("a batch over maxBytes splits",[("a",60),("b",60),("c",30)],[["b","c"]],["a"]),
 p("a file larger than maxBytes is unmarked",[("a",101),("b",1),("c",1)],[["b","c"]],["a"]),
 p("an empty batch has no set",[],[],[]),
]
json.dump(dict(version=1,policy=P,baseGuards=guards,setVerdicts=sets,setPlans=plans),open("atm-vectors.json","w"),ensure_ascii=False,indent=1)
print(len(guards),len(sets),len(plans))
