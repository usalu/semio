"""💽️ Ends when the free disk of one of the eight protected machines falls below the given GiB (as each publishes it itself, no question to the machine), and says every new low of two GiB. Usage: disk-bell.py <GiB> <hours>"""
import json,sys,time
low,end=float(sys.argv[1]),time.time()+3600*float(sys.argv[2]);seen={}
while time.time()<end:
    for m in('02','03','06','08','11','17','20','22'):
        try:d=json.load(open(f'/Users/Shared/semio-store/v1/origins/g1-m{m}/memory.json'));f=d['host']['swapVolumeFreeMegabytes']/1024
        except (OSError,ValueError,KeyError,TypeError):continue
        if f<seen.get(m,99)-2:seen[m]=f;print(time.strftime('%T'),m,'%.1f GiB'%f,flush=True)
        if f<low:print(time.strftime('%T'),f'BELOW {low:.0f}: g1-m{m} {f:.1f} GiB',flush=True);sys.exit(0)
    time.sleep(30)
