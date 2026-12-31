#!/usr/bin/env python3
"""🔑️ Gives a light copy its own empty `implementation/leases` and `.cache/scratch` folders: the folders on the way become folders of the copy whose other entries stay links to live. Every test puts its private capacity folder below `.cache/scratch`, and the lease guard refuses a store that lies behind a link. Nothing is removed but links inside the copy. Usage: own-leases.py <copy>"""
import os,sys
out=os.path.realpath(sys.argv[1]);assert out.startswith(os.path.realpath(os.path.expanduser("~/.local/share/semio"))+"/"),out
def own(*way):
    at=out
    for q in way[:-1]:
        at+="/"+q
        if os.path.islink(at):
            to=os.path.realpath(at);os.unlink(at);os.mkdir(at)
            for n in os.listdir(to):os.symlink(to+"/"+n,at+"/"+n)
        os.makedirs(at,exist_ok=True);assert os.path.realpath(at)==at,at
    at+="/"+way[-1]
    if os.path.islink(at):os.unlink(at)
    os.makedirs(at,exist_ok=True);assert os.path.realpath(at)==at,at
own(".🧬semio","🦑️repo","⚡️cache","implementation","leases");own(".cache","scratch");print("[copy] leases and scratch of its own")
