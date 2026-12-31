"""💽️ Runs one command of ours and ends it (its own process group only) when the free disk falls to a limit; refuses to start below the start limit. usage: bounded-disk-run.py <start GiB> <stop GiB> <log> <command>..."""
import os, shutil, signal, subprocess, sys, time
start, stop, log = float(sys.argv[1]), float(sys.argv[2]), sys.argv[3]; free = lambda: shutil.disk_usage('/System/Volumes/Data').free / 2 ** 30
if free() < start: print(f'not started: {free():.1f} GiB free, {start} needed'); sys.exit(75)
least = free(); began = time.time()
with open(log, 'w') as out:
    child = subprocess.Popen(sys.argv[4:], stdout=out, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True); ended = ''
    while child.poll() is None:
        time.sleep(3); least = min(least, free())
        if free() < stop and not ended: ended = ' ENDED BY THE DISK LIMIT'; os.killpg(child.pid, signal.SIGTERM)
    out.write(f'\nEXIT {child.returncode}{ended}; {time.time() - began:.0f} s, least free {least:.1f} GiB\n')
sys.exit(child.returncode)
