"""⏳️ Follows the free disk space of one worker from its own records in the fleet store (no call to the machine): ends when it falls below a limit, recovers above another or after the given minutes. Usage: python3 disk-watch.py <origin> <low GiB> <high GiB> <minutes>"""
import json,sys,time
o,low,high,minutes=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),float(sys.argv[4]); end=time.time()+minutes*60; seen=None
while time.time()<end:
    try: h=json.load(open(f"/Users/Shared/semio-store/v1/origins/{o}/host.json"))
    except Exception: time.sleep(5); continue
    if h["atMs"]!=seen:
        seen=h["atMs"]; free=h["disk"]["freeBytes"]/2**30; print(time.strftime("%H:%M:%S",time.localtime(seen/1000)),round(free,2),flush=True)
        if free<low: print("BELOW",low); sys.exit(2)
        if free>high: print("RECOVERED above",high); sys.exit(0)
    time.sleep(20)
print("time over, last record",time.strftime("%H:%M:%S",time.localtime((seen or 0)/1000)))
