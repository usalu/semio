"""⏳️ How long this machine's sync has run without a restart, in seconds: the age of the youngest `replica run` process for this machine's own checkout (a trial's sync in another folder does not count); 0 when none runs or it cannot be read, so whoever asks waits. Holds also the priority of our runs (`LOW`): nice 19 alone; `taskpolicy -c utility` made 1,298 small file operations take 17 to 20 s instead of 0.4 to 2 s (30 December, 21:22, load 48), and `taskpolicy -b` starved a run to 21 kB/s. Import, or: python3 -I sync_age.py [--breathe]"""
import json,os,re,subprocess,time
CALM=900
BEAT=os.path.expanduser("~/Documents/semio/.cache/f/boot/beat.json")
LOW=["/usr/bin/nice","-n","19"]
def beat():
    """💓️ Seconds since the sync's last beat; 999 when it cannot be read."""
    try:return max(0,time.time()-json.load(open(BEAT))["wallMs"]/1000)
    except (OSError,ValueError,KeyError,TypeError):return 999
def breathe(longest=600):
    """🫁️ Waits between two steps of a run while the last beat is older than 10 seconds, at most ten minutes."""
    end=time.time()+longest;told=False
    while beat()>10 and time.time()<end:
        if not told:print("[light] the last beat of the sync is older than 10 s, waiting between two files",flush=True);told=True
        time.sleep(2)
HOME=os.path.expanduser("~/Documents/semio")
def ours(command):
    """🏠️ Whether this is the sync of the machine's own checkout: its `--worktree` names it, or it names none."""
    if not re.search(r"/native/repo replica run(\s|$)",command) or command.startswith(("sh ","/bin/")):return False
    w=re.search(r"\s--worktree[ =](.*?)(?=\s--|$)",command);return w is None or w[1].rstrip("/ ")==HOME
def age():
    try:out=subprocess.run(["/bin/ps","-axo","etime=,command="],capture_output=True,timeout=20).stdout.decode("utf8","replace")
    except (OSError,subprocess.TimeoutExpired):return 0
    found=[]
    for l in out.split("\n"):
        m=re.match(r"\s*(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+)\s+(.*)",l)
        if m and ours(m[5]):found.append(((int(m[1] or 0)*24+int(m[2] or 0))*60+int(m[3]))*60+int(m[4]))
    return min(found,default=0)
if __name__=="__main__":
    import sys
    breathe() if sys.argv[1:]==["--breathe"] else print(age(),round(beat(),1))
