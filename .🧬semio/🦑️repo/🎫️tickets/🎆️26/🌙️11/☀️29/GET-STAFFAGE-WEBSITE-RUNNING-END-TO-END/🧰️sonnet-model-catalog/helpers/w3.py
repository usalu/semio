import subprocess,time,sys
td=open("/tmp/td.txt").read().strip()
p=f"/Users/ueli/Documents/semio/{td}/🗑️generated/sonnet-model-catalog/mem-patio.out"
end=time.time()+float(sys.argv[1])
def build(): return "capacity run --memory=2800" in subprocess.run(["ps","-axo","command="],capture_output=True,text=True).stdout
while time.time()<end:
    t=open(p).read()
    if "[mem] patio" in t or "[mem] over" in t or not build(): break
    time.sleep(3)
print("build running:",build())
L=[l for l in open(p).read().splitlines() if l.startswith("[mem]")]
print(len(L)); print("\n".join(L[::max(1,len(L)//10)][-12:]))
