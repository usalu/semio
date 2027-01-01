"""🚧️ Lays the barrier for other heavy work at a set time before the memory trial, and takes it away again if the trial has not begun by the second time. barrier-before-memory.py <HH:MM lay> <HH:MM give up>"""
import os,sys,time
H=os.path.expanduser("~/.local/share/semio/");L=H+"light-turns/another-heavy-turn";W="change-sets: memory trial"
at=lambda t:time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+t,"%Y-%m-%d %H:%M"))
time.sleep(max(0,at(sys.argv[1])-time.time()))
if os.path.exists(L):print(time.strftime("%T"),"a barrier lies there already:",open(L).read().strip())
else:open(L,"w").write(f"{W} begins soon, laid {time.strftime('%T')}\n");print(time.strftime("%T"),"laid",flush=True)
while time.time()<at(sys.argv[2]):
    if os.path.isdir(H+"trial-memory-15"):print(time.strftime("%T"),"the trial has begun, it takes the barrier away itself");sys.exit()
    time.sleep(5)
if os.path.exists(L) and open(L).read().startswith(W):os.unlink(L);print(time.strftime("%T"),"NOT BEGUN: barrier taken away again")
