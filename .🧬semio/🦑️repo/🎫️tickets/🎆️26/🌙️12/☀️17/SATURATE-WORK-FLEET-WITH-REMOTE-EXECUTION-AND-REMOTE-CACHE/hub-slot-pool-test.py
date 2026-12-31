#!/usr/bin/env python3
"""🎟️ Real programs at hub-slot.py in a folder of their own: a type check in a pool copy works beside a compile, two of them never at once, two compiles never, and without the file `pool-slot` everything goes one after the other. Usage: hub-slot-test.py [<hub-slot.py>]"""
import os,subprocess,sys,tempfile,time
P=os.path.abspath((sys.argv[1:] or [os.path.dirname(os.path.abspath(__file__))+"/hub-slot.py"])[0])
def play(open_,runs):
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(d+"/s");open(d+"/s/width","w").write("1")
        if open_:open(d+"/s/pool-slot","w").close()
        body='#!/bin/sh\necho "in $1" >> "$2/log"; while [ ! -e "$2/go-$1" ]; do sleep .05; done; echo "out $1" >> "$2/log"\n'
        for n in("typecheck-in-finished-pool.sh","compile.sh"):open(d+"/"+n,"w").write(body)
        env={**os.environ,"HUB_SLOT_DIRECTORY":d+"/s"};env.pop("HUB_SLOT_FIRST",None);log=lambda:open(d+"/log").read().split("\n")[:-1] if os.path.exists(d+"/log") else []
        ps=[];seen=[]
        for k,n in runs:ps.append(subprocess.Popen([sys.executable,"-I",P,"s","sh",d+"/"+k,n,d],env=env,stdout=subprocess.DEVNULL));time.sleep(.6)
        for _,n in runs:
            time.sleep(4.5);inside=[l[3:] for l in log() if l.startswith("in ") and "out "+l[3:] not in log()];seen.append(sorted(inside));[open(d+"/go-"+x,"w").close() for x in inside[:1]]
        for _ in range(12):
            for _,n in runs:open(d+"/go-"+n,"w").close()
            time.sleep(.2)
        assert [p.wait(40) for p in ps]==[0]*len(ps);return seen
T,C="typecheck-in-finished-pool.sh","compile.sh"
a=play(True,[(C,"c1"),(C,"c2"),(T,"t1"),(T,"t2")]);assert a[0]==["c1","t1"] and all(sum(x[0]=="c" for x in s)<=1 and sum(x[0]=="t" for x in s)<=1 for s in a),a
b=play(False,[(C,"c1"),(T,"t1")]);assert b[0]==["c1"] and all(len(s)<=1 for s in b),b
with tempfile.TemporaryDirectory() as d:
    os.makedirs(d+"/s");open(d+"/s/width","w").write("1");open(d+"/s/pool-slot","w").close();open(d+"/beat","w").write("1");open(d+"/"+T,"w").write('while [ ! -e "$1/end" ]; do sleep .05; done\n')
    env={**os.environ,"HUB_SLOT_DIRECTORY":d+"/s","HUB_SLOT_TEST_BEAT":d+"/beat"};p=subprocess.Popen([sys.executable,"-I",P,"s","sh",d+"/"+T,d],env=env,stdout=subprocess.PIPE,text=True);time.sleep(5);assert os.path.exists(d+"/s/pool-slot"),"a steady beat leaves it open"
    open(d+"/beat","w").write("8");end=time.time()+20
    while os.path.exists(d+"/s/pool-slot"):assert time.time()<end,"must close";time.sleep(.1)
    assert p.poll() is None,"the running step goes on";open(d+"/end","w").close();assert p.wait(20)==0 and "8 s old" in open(d+"/s/pool-slot-closed").read()
print("passes: beside a compile only one type check in a pool copy, never two compiles; without the file one after the other; a late beat closes the slot and lets the step go on")
