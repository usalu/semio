import sys,os,time
time.sleep(float(sys.argv[1]));n=0;last=b''
while True:
    b=os.read(0,65536)
    if not b: break
    n+=len(b); last=(last+b)[-20:]; time.sleep(0.02)
print(sys.argv[2],n,last)
