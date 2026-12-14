import time,sys
td=open("/tmp/td.txt").read().strip()
G=f"/Users/ueli/Documents/semio/{td}/🗑️generated/sonnet-model-catalog"
end=time.time()+float(sys.argv[1])
def rd(n):
    try: return open(G+"/"+n).read()
    except: return ""
while time.time()<end:
    if "[mem] patio" in rd("mem-patio.out") or "[mem] over" in rd("mem-patio.out"): break
    time.sleep(3)
L=[l for l in rd("mem-patio.out").splitlines() if l.startswith("[mem]")]
print("mem lines",len(L)); print("\n".join(L[::max(1,len(L)//10)][-12:]))
print("verify:",rd("verify.out"))
