import os, subprocess, sys, time
block = bytearray(8 * 1024 * 1024)
for i in range(0, len(block), 4096): block[i] = 1
if len(sys.argv) == 1:
    child = subprocess.Popen([sys.executable, __file__, 'child'], stdout=subprocess.PIPE, text=True)
    child.stdout.readline()
    print(child.pid, flush=True)
else:
    print('ready', flush=True)
time.sleep(30)
