"""🐍️ Writes one small file and syncs it every 100 ms until its input ends, then prints the longest gap between two writes in milliseconds. Usage: <file>"""
import os, sys, threading, time
stop = threading.Event()
def watch(): sys.stdin.read(); stop.set()
threading.Thread(target=watch, daemon=True).start()
longest, last = 0.0, time.monotonic()
while not stop.is_set():
    with open(sys.argv[1], "w") as file: file.write("x"); file.flush(); os.fsync(file.fileno())
    now = time.monotonic(); longest = max(longest, now - last); last = now
    time.sleep(.1)
print(round(max(longest, time.monotonic() - last) * 1000), flush=True)
