#!/usr/bin/env python3
"""🧹️ Moves finished light copies aside; copies-cleaner.py clears them at a calm hour; only folders directly below `bounded-mirrors`, never through a link. Usage: copy-aside.py <name>..."""
import os,sys
home=os.path.realpath(os.path.expanduser("~/.local/share/semio/bounded-mirrors"));gone=[]
for n in sys.argv[1:]:
    p=os.path.join(home,n)
    if "/" in n or n.startswith(".") or os.path.islink(p) or not os.path.isdir(p):print("not a copy:",n);continue
    g=f"{home}/.gone-{n}-{os.getpid()}";os.rename(p,g);gone.append(g)
print(len(gone),"set aside")
