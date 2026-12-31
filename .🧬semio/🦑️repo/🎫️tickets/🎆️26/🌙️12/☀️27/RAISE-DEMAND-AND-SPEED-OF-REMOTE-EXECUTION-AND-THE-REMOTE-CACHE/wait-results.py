"""⏳️ Waits for the next finished run of the light line among the given job name parts, prints its verdict lines and ends. Usage: python3 -I wait-results.py <minutes> <part> [<part>...]"""
import glob, os, re, sys, time
J = os.path.expanduser("~/.local/share/semio/light-turns/jobs/")
until, parts = time.time() + 60 * int(sys.argv[1]), sys.argv[2:]
while time.time() < until:
    done = [p for part in parts for p in glob.glob(glob.escape(J) + "*" + part + "*.result") if os.path.getsize(p)]
    if done:
        for p in done:
            print(time.strftime("%T"), os.path.basename(p))
            for line in open(p[:-7] + ".log", encoding="utf8", errors="replace"):
                if re.match(r"\[check\]|\(fail\)|OFFICIAL|error:", line): print(line.rstrip()[:320])
        sys.exit(0)
    time.sleep(10)
print("time over", time.strftime("%T"))
