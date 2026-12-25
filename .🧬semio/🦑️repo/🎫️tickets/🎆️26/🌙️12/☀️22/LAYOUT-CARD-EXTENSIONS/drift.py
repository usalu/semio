"""🛟️ Lists files of the Layout folders that differ from the saved state of 25 December 00:55, oldest change first: drift.py."""
import os,difflib,time
from pathlib import Path
live,base=Path('.'),Path.home()/'.lfb/eb3249306416';rows=[]
for root in ('✏️s/🔌️plugins/📏️layout','✏️s/🧑‍💻dev/🎭️variants/📏️layout','🌎️hub/🧩️compositions/📏️layout'):
    seen=set()
    for side in (live,base):
        for folder,names,files in os.walk(side/root):
            names[:]=[n for n in names if n not in('node_modules','target','🗑️generated','🤖️generated')]
            seen|={os.path.relpath(os.path.join(folder,f),side) for f in files}
    for path in seen:
        old,new=base/path,live/path
        if not new.exists(): rows.append((0,'GONE',path,''));continue
        if not old.exists(): rows.append((new.stat().st_mtime,'NEW',path,''));continue
        a,b=old.read_bytes(),new.read_bytes()
        if a==b: continue
        try:
            lines=list(difflib.unified_diff(a.decode().splitlines(),b.decode().splitlines(),n=0,lineterm=''));note=f"+{sum(l[0]=='+' for l in lines)-1} -{sum(l[0]=='-' for l in lines)-1}"
        except UnicodeDecodeError: note='binary'
        rows.append((new.stat().st_mtime,'DIFF',path,note))
for at,kind,path,note in sorted(rows): print(kind,time.strftime('%d %H:%M',time.localtime(at)) if at else '-',note,path.split('any/')[-1][-110:])
