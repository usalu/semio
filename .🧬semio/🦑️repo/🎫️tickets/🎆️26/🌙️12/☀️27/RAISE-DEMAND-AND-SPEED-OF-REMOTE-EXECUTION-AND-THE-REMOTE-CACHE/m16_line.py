"""🚶️ The one line of jobs for g1-m16, shared by test-on-m16.py, check-on-m16.py and check-stages-on-m16.py. One job at a time. Who has room goes first, the smallest before the larger, equal ones by age; a job without room steps aside and stays in the line; M16_FIRST=1 (only on the word of the main session) stands before all others that have room. `after` is the hour before which a job does not start (large checks: 22; `M16_AFTER=22` for anything else that can wait for the evening). Import from a script beside it. TEST_ON_MACHINE (set by `test-on-m16.py --on`) names another machine, which has a line of its own."""
import fcntl,json,os,time
HOME=os.path.expanduser("~/");W=os.environ.get("TEST_ON_MACHINE") or "g1-m16";N=HOME+".local/share/semio/test-on-"+W.split("-",1)[1];Q=N+".queue/";LOCK=N+".lock";B=f"/Users/Shared/semio-store/v1/origins/{W}/";MARKS=".cache/f/sidecars/build-scheduler.drain.json"
def state():
    h=json.load(open(B+"memory.json"))["host"];g=json.load(open(B+"grants.json"));top=g["top"]
    if time.time()*1000-g["atMs"]>9e4:raise ValueError("its figures are older than 90 seconds")
    a=h["availableMegabytes"];room=a-2457-min(a,1228,max(0,h["swapUsedMegabytes"]-4096)//2)-sum(max(0,x["bookedMegabytes"]-(x["observedMegabytes"] or 0)) for x in top)-max(0,g["bookedMegabytes"]-sum(x["bookedMegabytes"] for x in top))
    return room,h["swapUsedMegabytes"],round(h["swapVolumeFreeMegabytes"]/1024,2)
def why(need,after=None):
    if after is not None and 6<=time.localtime().tm_hour<after:return f"it waits for the evening, {after}:00"
    row=next((r for r in json.load(open(MARKS))["rows"] if r["origin"]==W and r["untilMs"]>time.time()*1000),None)
    if row:return "closed: "+row["reason"]
    room,_,disk=state()
    if disk<9:return f"disk {disk} GiB, below 9"
    return None if room>=need else f"room {round(room)} MB, needs {need}"
class Line:
    def __init__(self,need,say,after=None,hours=14):self.need=need;self.say=say;self.after=after or int(os.environ.get("M16_AFTER") or 0) or None;self.end=time.time()+3600*hours;self.name=f"{time.time_ns()}-{os.getpid()}";self.since=time.time();self.front=0 if os.environ.get("M16_FIRST") else 1;self.lock=None
    def tell(self,ready):
        text=json.dumps({"need":self.need,"front":self.front,"since":self.since,"ready":ready,"atMs":int(time.time()*1000)});part=Q+"."+self.name
        with open(part,"w") as f:f.write(text)
        os.replace(part,Q+self.name)
    def before(self):
        ready=all_=0;own=(self.front,self.need,self.since)
        for name in os.listdir(Q):
            if name.startswith(".") or name==self.name:continue
            try:os.kill(int(name.split("-")[1]),0)
            except (ProcessLookupError,ValueError,IndexError):
                try:os.unlink(Q+name)
                except FileNotFoundError:pass
                continue
            except PermissionError:pass
            try:row=json.load(open(Q+name))
            except (OSError,ValueError):row=None
            if row is None:
                first=name.startswith("0-") or int(name.split("-")[0])<self.since*1e9;ready+=first;all_+=1;continue
            all_+=1;ready+=row["ready"] and time.time()*1000-row["atMs"]<60000 and (row["front"],row["need"],row["since"])<own
        return ready,all_
    def __enter__(self):
        os.makedirs(Q,exist_ok=True);lock=open(LOCK,"w");said=0;last=None
        while True:
            try:reason=why(self.need,self.after)
            except (OSError,ValueError,KeyError) as error:reason=f"figures unreadable: {error}"
            self.tell(reason is None);ready,others=self.before()
            if reason is None and ready==0:
                try:fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);self.lock=lock;return self
                except BlockingIOError:pass
            if time.time()>self.end:self.__exit__();raise TimeoutError(reason or "no turn")
            if time.time()-said>600 or (reason is None)!=(last is None):said=time.time();self.say("in line for "+W+",",others,"other(s) waiting;",reason or f"has room, {ready} before it")
            last=reason;time.sleep(5)
    def __exit__(self,*_):
        if self.lock:self.lock.close();self.lock=None
        try:os.unlink(Q+self.name)
        except FileNotFoundError:pass
