"""🆘 For a Mac in need whose long sync rounds delay its disk record: RING below <GiB>, or when neither its disk record nor the step of its sync has been renewed for ten minutes. Store only, every 15 seconds. Usage: in-need-bell.py <g1-m15> <GiB> <hours>"""
import json,sys,time
m,low,hours=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]);S=f"/Users/Shared/semio-store/v1/origins/{m}/";end=time.time()+hours*3600
while time.time()<end:
    try:h=json.load(open(S+"host.json"));a=json.load(open(S+"activity.json"))
    except (OSError,ValueError):time.sleep(5);continue
    f=h["disk"]["freeBytes"]/2**30;age=time.time()-max(h["atMs"],a["wallMs"])/1000
    if f<low or age>600:print(time.strftime("%T"),"RING",m,f"{f:.2f} GiB, last sign {age:.0f} s ago, swap",h["memory"]["swapUsedMegabytes"],flush=True);break
    time.sleep(15)
