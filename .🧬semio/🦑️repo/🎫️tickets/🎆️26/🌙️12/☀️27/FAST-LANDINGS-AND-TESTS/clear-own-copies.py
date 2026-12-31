#!/usr/bin/env python3
"""🧹️ clear-own-copies.py <folder name>...: removes leftover copies of would-promote.py directly below /private/tmp, only those named, one after the other. Skips a name of another form, a link, a folder of somebody else and one that a program holds open. Never follows a link, says what each one freed."""
import os,re,shutil,subprocess,sys,time
free=lambda:shutil.disk_usage("/System/Volumes/Data").free//2**20
for n in sys.argv[1:]:
    p="/private/tmp/"+n
    if not re.fullmatch(r"wp[a-z0-9_]{8}",n) or os.path.islink(p) or not os.path.isdir(p) or os.stat(p).st_uid!=os.getuid():print(n,"skipped: not such a copy",flush=True);continue
    if subprocess.run(["/usr/bin/pgrep","-f",n],capture_output=True,text=True).stdout.split() not in ([],[str(os.getpid())]):print(n,"skipped: a program names it",flush=True);continue
    a,t=free(),time.time()
    for base,_,_ in os.walk(p):
        try:os.chmod(base,0o755)
        except OSError:pass
    shutil.rmtree(p,ignore_errors=True);print(n,"gone" if not os.path.lexists(p) else "PARTLY LEFT",f"{time.time()-t:.0f} s, {free()-a} MiB freed",flush=True)
