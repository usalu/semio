"""🔔 Ends when the light watch writes a new EVENT line, or when it has written nothing for five minutes. Holds nothing. Usage: watch-light-tail.py"""
import os,sys,time
p=os.path.expanduser('~/.local/share/semio/watch-2026-12-29.log');h=open(p);h.seek(0,2)
while True:
    L=[l for l in h.readlines() if ' EVENT ' in l and 'before None' not in l and not (' server over ' in l and '📕️norm' in l)]
    if L: time.sleep(8);L+=[l for l in h.readlines() if ' EVENT ' in l and 'before None' not in l and not (' server over ' in l and '📕️norm' in l)];print(''.join(l[:700]+('\n' if len(l)>700 else '') for l in L[:8]));sys.exit()
    if time.time()-os.path.getmtime(p)>300: print('THE LIGHT WATCH IS SILENT since',time.strftime('%T',time.localtime(os.path.getmtime(p))));sys.exit()
    time.sleep(4)
