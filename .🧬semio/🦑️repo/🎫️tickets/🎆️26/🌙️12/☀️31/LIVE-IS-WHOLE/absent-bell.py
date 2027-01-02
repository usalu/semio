"""🔔 Every two minutes: does live name module files that do not exist, in the busy folders? Rings (ends) when a new one goes missing; one that has come is only noted; prints both lists. Usage, from the checkout root: python3 -I absent-bell.py <hours> [--base: the base crates of the framework instead, asked every minute]"""
import importlib.util,os,sys,time
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location('m',T+'/mods-without-file.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
O="🧰️framework/🛍️products/💻️os/🔨️modules/";B="🧰️framework/🔨️modules/";F=[B+d for d in sorted(os.listdir(B)) if os.path.isdir(B+d) and d!="🖱️ui"] if "--base" in sys.argv else [O+"🔌️plugin",O+"🏪️store",O+"📺️renderer","✏️s/🔌️plugins/🪺️nest","✏️s/🔌️plugins/🖍️draw","✏️s/🔌️plugins/🔱️trinity"]
look=lambda:{q for f in F for q,_ in m.absent(f)}
old=look();print(time.strftime('%T'),len(old),'absent at the start',flush=True);end=time.time()+float(sys.argv[1])*3600
while time.time()<end:
    time.sleep(60 if "--base" in sys.argv else 120);now=look()
    if now<old:old=now;print(time.strftime('%T'),len(now),'absent, some have come',flush=True);continue
    if now!=old:
        time.sleep(20 if "--base" in sys.argv else 60);now=look()
        if now!=old:print(time.strftime('%T'),len(now),'absent now');print(*['  NEW  '+q for q in sorted(now-old)]+['  THERE  '+q for q in sorted(old-now)],sep='\n');break
