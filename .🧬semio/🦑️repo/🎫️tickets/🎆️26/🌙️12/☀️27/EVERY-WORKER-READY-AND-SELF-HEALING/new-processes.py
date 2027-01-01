"""🧮️ Counts the new processes of this machine per second over <seconds>: macOS gives numbers in rising order up to 99,999 and then begins again, so the distance between two own short programs, read every two seconds, is the number of programs begun between them. Also samples how many children the process <pid> has. Usage: new-processes.py <seconds> [pid]"""
import os,subprocess,sys,time
def number():
    p=subprocess.Popen(["/usr/bin/true"]);p.wait();return p.pid
s=float(sys.argv[1]);pid=sys.argv[2] if len(sys.argv)>2 else None;a=number();t=time.time();n=own=0;kids=set()
while time.time()-t<s:
    for _ in range(8):
        time.sleep(.25)
        if pid:kids|=set(subprocess.run(["/usr/bin/pgrep","-P",pid],capture_output=True,text=True).stdout.split());own+=1
    b=number();n+=(b-a)%99900;own+=1;a=b
d=time.time()-t;print(time.strftime("%T"),f"{(n-own)/d:.1f} new processes a second over {d:.0f} s, load {os.getloadavg()[0]:.0f}"+(f", {len(kids)} different children of {pid} seen in {own*8//9} looks" if pid else ""),flush=True)
