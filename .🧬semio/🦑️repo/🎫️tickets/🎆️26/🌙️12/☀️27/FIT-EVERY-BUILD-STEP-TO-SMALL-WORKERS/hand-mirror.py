#!/usr/bin/env python3
"""✋ Lays a tiny copy to try a stage's file by hand: everything links to live, but the root files are real (`repo` accepts no linked package.json) and every folder on the way to a file of the stage is a folder of the copy, so nothing is ever written through a link into live (`mkdir -p` and `cp` into an older mirror did exactly that on 30 December, 20:22). Start it under no-write-to-live.sh. What a program started in the copy writes behind the links still goes to live, as from any checkout. Usage: hand-mirror.py <stage name> <folder that does not exist>"""
import os,shutil,sys
L="/Users/ueli/Documents/semio";name,out,*named=sys.argv[1:];T=os.path.expanduser(f"~/.local/share/semio/{name}/tree")
if os.path.lexists(out):sys.exit("exists already: "+out)
os.mkdir(out);out=os.path.realpath(out);assert not (out+"/").startswith(L+"/"),"must not lie in live"
def fill(to,source):
    for n in os.listdir(source) if os.path.isdir(source) else ():os.symlink(source+"/"+n,to+"/"+n)
fill(out,L);made=0
for n in os.listdir(out):
    if os.path.isfile(L+"/"+n):os.unlink(out+"/"+n);shutil.copyfile(L+"/"+n,out+"/"+n)
own=[os.path.relpath(os.path.join(b,f),T) for b,_,fs in os.walk(T) for f in fs if not f.startswith("._")]
for rel in dict.fromkeys(own+[os.path.normpath(n) for n in named]):
        assert not rel.startswith(("/","..")),rel
        text=T+"/"+rel if rel in own else L+"/"+rel;at,live=out,L
        for part in os.path.dirname(rel).split("/"):
            at+="/"+part;live+="/"+part
            if os.path.islink(at):os.unlink(at)
            if not os.path.isdir(at):os.mkdir(at);fill(at,live)
        o=out+"/"+rel
        if os.path.lexists(o):os.unlink(o)
        assert os.path.realpath(os.path.dirname(o))==os.path.dirname(o),o
        shutil.copyfile(text,o);made+=1
print(made,"files laid as own files in",out)
print("NOTE: every other file is a link, and a test that is a link finds its neighbours in LIVE: it then tests live, not the stage (30 December, 22:40: a red test looked green). Name such tests after the folder, and they become files of their own.")
