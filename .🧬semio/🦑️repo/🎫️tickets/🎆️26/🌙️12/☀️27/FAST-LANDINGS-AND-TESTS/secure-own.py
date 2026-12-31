#!/usr/bin/env python3
"""🗄️ secure-own.py <machine, m08> <part of a path>...: fetches every text that the hub's list calls a machine's own below these path parts, in questions of eight files, and keeps those that no journal carried in own-texts-secured/<machine>. Reads the machine, changes nothing there. Run it with `light-keeper.py apart`, a large set takes minutes."""
import importlib.util,json,os,sys
s=importlib.util.spec_from_file_location("o",os.path.dirname(os.path.abspath(__file__))+"/own-texts.py");o=importlib.util.module_from_spec(s);s.loader.exec_module(o)
m,parts=sys.argv[1],sys.argv[2:];want=sorted(p for p,v in json.load(open(o.S+"unsent-by-path.json",encoding="utf8"))["paths"].items() if any(x["machine"]=="g1-"+m for x in v) and all(q in p for q in parts));print(len(want),"files",flush=True);got={}
for i in range(0,len(want),8):got.update(o.ask(m,want[i:i+8]) or {});print(len(got),"answered",flush=True)
x={v for p,v in got.items() if v and len(v)==64 and v!=o.sha(o.L+p)};c=o.carried(x)
for p in want:
    v=got.get(p,"no answer");print("missing there" if v is None else v if len(v)!=64 else "as live" if v not in x else "was sent once" if v in c else ("SECURED " if o.secure("g1-"+m,p,v) else "NOT SECURED ")+v[:8],"|",p[-100:],flush=True)
