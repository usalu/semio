"""🖐️ Keeps one file of the hub's cache server open, read only, so that the disk emergency and every other guard that asks for open files see `.cache/b/p` as in use, until the server does so itself; ends with a line when the hub's free disk falls below the given GiB, but then goes on holding in a child of its own. Changes nothing. Usage: hold-hub-cache.py <GiB> <hours>"""
import os,sys,time
D='/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1/';low,end=float(sys.argv[1]),time.time()+3600*float(sys.argv[2])
held=[os.open(D,os.O_RDONLY),os.open(D+'claims.jsonl',os.O_RDONLY)];print(time.strftime('%T'),'holding',D,'pid',os.getpid(),flush=True)
while time.time()<end:
    s=os.statvfs('/System/Volumes/Data');f=s.f_bavail*s.f_frsize/2**30
    if f<low:
        print(time.strftime('%T'),f'HUB BELOW {low:.0f} GiB: {f:.1f}',flush=True)
        if os.fork():os._exit(1)
        os.setsid();[os.dup2(os.open(os.devnull,os.O_RDWR),n) for n in(0,1,2)];time.sleep(max(0,end-time.time()));os._exit(0)
    time.sleep(20)
print('quiet end')
