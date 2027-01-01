"""⏲️ One line every <minutes> with the free disk of the named Macs, and the end when all have stayed above <floor> GiB for two lines or when it is time to send one. Usage: three-figures.py <minutes> <floor> <g1-m22>…"""
import json,sys,time
m,f,M=float(sys.argv[1]),float(sys.argv[2]),sys.argv[3:];t=time.time()
while time.time()-t<m*60:time.sleep(5)
v={x:json.load(open("/Users/Shared/semio-store/v1/origins/"+x+"/host.json"))["disk"]["freeBytes"]/2**30 for x in M};print(time.strftime("%H:%M"),"GiB free:"," | ".join(f"{x[3:]} {n:.1f}" for x,n in v.items()),"| ALL ABOVE" if min(v.values())>f else "")
