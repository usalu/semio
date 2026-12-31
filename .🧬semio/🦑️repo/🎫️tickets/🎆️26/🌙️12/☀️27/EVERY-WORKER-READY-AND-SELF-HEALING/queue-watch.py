"""📥️ Says how the waiting files of one machine fall, at every change of 100 and at the end; ends at fewer than 20, below <GiB> free, or after <minutes>. Reads only. Usage: queue-watch.py <g1-m03> <GiB> <minutes>"""
import json,sys,time
S=f'/Users/Shared/semio-store/v1/origins/{sys.argv[1]}/';end=time.time()+60*float(sys.argv[3]);last=None
while time.time()<end:
    try:q=json.load(open(S+'attest.json'))['queue']['incoming'];f=json.load(open(S+'memory.json'))['host']['swapVolumeFreeMegabytes']/1024
    except(OSError,ValueError,KeyError):time.sleep(5);continue
    if last is None or abs(q-last)>=100 or q<20 or f<float(sys.argv[2]):print(time.strftime('%T'),q,'waiting',f'{f:.1f} GiB free',flush=True);last=q
    if q<20 or f<float(sys.argv[2]):sys.exit(0)
    time.sleep(10)
print(time.strftime('%T'),'time over:',q,'waiting',f'{f:.1f} GiB free')
