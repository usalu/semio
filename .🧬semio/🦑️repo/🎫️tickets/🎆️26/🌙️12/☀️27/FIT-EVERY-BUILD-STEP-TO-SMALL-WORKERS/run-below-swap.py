"""🧯️ Runs one command of ours and ends it the regular way (SIGINT, as Ctrl+C) once swap stays above a limit for 30 seconds. Usage: run-below-swap.py <limit MB> <log> -- <command>..."""
import re, signal, subprocess, sys, time
limit = float(sys.argv[1]); log = open(sys.argv[2], "w"); child = subprocess.Popen(sys.argv[4:], stdout=log, stderr=subprocess.STDOUT); high = 0; asked = False; top = 0.0; start = time.time()
while child.poll() is None:
    used = float(re.search(r"used = ([\d.]+)M", subprocess.run(["sysctl", "-n", "vm.swapusage"], capture_output=True, text=True).stdout).group(1)); top = max(top, used)
    high = high + 1 if used > limit else 0
    if high >= 6 and not asked: asked = True; print(time.strftime("%H:%M:%S"), "swap", used, "MB: asked to stop", flush=True); child.send_signal(signal.SIGINT)
    time.sleep(5)
print(time.strftime("%H:%M:%S"), "exit", child.returncode, f"after {time.time()-start:.0f} s, highest swap {top:.0f} MB")
