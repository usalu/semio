"""🔔️ Rings when a machine has had more than <GiB> free for 60 s, by its own record; ends after <hours>. Reads only. Usage: disk-above.py <g1-m03> <GiB> <hours>"""
import json,sys,time
m,g,end=sys.argv[1],float(sys.argv[2]),time.time()+3600*float(sys.argv[3]);since=None
while time.time()<end:
    try:f=json.load(open(f'/Users/Shared/semio-store/v1/origins/{m}/memory.json'))['host']['swapVolumeFreeMegabytes']/1024
    except(OSError,ValueError,KeyError):f=0
    since=(since or time.time()) if f>g else None
    if since and time.time()-since>60:print(time.strftime('%T'),m,f'{f:.1f} GiB free');sys.exit(0)
    time.sleep(10)
print('end, never above',g)
