"""📈️ Writes every new memory reading of one machine, one line each: time, available, level, and the observed memory of all remote jobs there together. Usage: python3 -I memory-of-one-machine.py <machine> <minutes> <log>"""
import json,sys,time
B=f"/Users/Shared/semio-store/v1/origins/{sys.argv[1]}/";end=time.time()+60*float(sys.argv[2]);last=None
while time.time()<end:
    try:m=json.load(open(B+"memory.json"));g=json.load(open(B+"grants.json"))
    except (OSError,ValueError):time.sleep(1);continue
    if (m["atMs"],g["atMs"])!=last:last=(m["atMs"],g["atMs"]);open(sys.argv[3],"a").write(f"{time.strftime('%H:%M:%S',time.localtime(max(last)/1000))} available {m['host']['availableMegabytes']} {m['level']} remote {[x['observedMegabytes'] for x in g['top'] if x['operation']=='remote-execution']}\n")
    time.sleep(2)
