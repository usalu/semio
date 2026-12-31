"""🗣️ mesh_ask.py over one `repo fleet mesh call --lines` process: the same `turn` and `ask` with the same rules about `rest`, `truncated`, `partly` and `Incomplete`, but `repo` starts once and not once per question. A process that dies is started again once per question; if that one dies too, `ask` gives up with what it has. A silent process is ended after `seconds` (plus `START` for the first answer of a new one).
Use: ns={}; exec(open(<this file>).read(),ns); rows=ns['ask']('m20','read',paths)
Needs the stage mesh-call-asks-many live and promoted; until then only mesh-lines-test.py runs it, against a pretended process."""
import json,os,queue,subprocess,threading,time
COMMAND=["repo","fleet","mesh","call","--lines","--language=en"];CHECKOUT="/Users/ueli/Documents/semio";LOCK="~/.local/share/semio/mesh-one.lock";PAUSE=5;START=600
class Incomplete(RuntimeError):pass
class Died(RuntimeError):pass
def turn():
    """🎟️ The one place for a question to a machine: whoever holds this file asks, all others wait."""
    import fcntl
    h=open(os.path.expanduser(LOCK),"w");fcntl.flock(h,fcntl.LOCK_EX);return h
class Stream:
    """🔌️ One `--lines` process and the answers it has written so far."""
    def __init__(self):
        self.process=subprocess.Popen(COMMAND,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,cwd=CHECKOUT,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
        self.lines=queue.Queue();self.asked=0;threading.Thread(target=self.read,daemon=True).start()
    def read(self):
        for line in self.process.stdout:self.lines.put(line)
        self.lines.put(None)
    def end(self):
        self.process.kill();self.process.wait()
        try:self.process.stdin.close()
        except OSError:pass
    def question(self,origin,verb,body,seconds):
        """❓️ The answer line of one question; `Died` when the process ends first, `TimeoutExpired` when it stays silent."""
        self.asked+=1;until=time.monotonic()+seconds+(START if self.asked==1 else 0)
        try:self.process.stdin.write((json.dumps({"id":self.asked,"origin":origin,"verb":verb,"input":body},ensure_ascii=False)+"\n").encode());self.process.stdin.flush()
        except OSError:raise Died
        while True:
            try:line=self.lines.get(timeout=max(0,until-time.monotonic()))
            except queue.Empty:raise subprocess.TimeoutExpired(COMMAND,seconds)
            if line is None or not line.endswith(b"\n"):raise Died
            if not line.startswith(b'{"'):continue
            answer=json.loads(line)
            if answer.get("id")==self.asked:return answer
STREAM=None
def close():
    """🚪️ Ends the open process, if any."""
    global STREAM
    if STREAM:STREAM.end();STREAM=None
def line(origin,verb,body,seconds):
    """🔁️ One question on the open process, on a new one once if it died."""
    global STREAM
    for again in(False,True):
        STREAM=STREAM or Stream()
        try:return STREAM.question(origin,verb,body,seconds)
        except Died:
            close()
            if again:raise
        except (ValueError,subprocess.TimeoutExpired):close();raise
def ask(machine,verb,items,size=None,seconds=170,partly=False,runner=None):
    key={"read":"paths","listing":"dirs"}[verb];name={"read":"path","listing":"dir"}[verb];size=size or {"read":60,"listing":400}[verb];left=list(dict.fromkeys(items));rows={};stuck=0;dead=""
    def once(part):
        with turn():return line("g1-"+machine.replace("g1-",""),verb,{key:part},seconds)["answer"]["result"]
    while left and stuck<4:
        part=left[:size]
        try:answer=(runner or once)(part)
        except Died:dead=", the process died twice";break
        except (ValueError,KeyError,subprocess.TimeoutExpired):
            stuck+=1;size=max(1,size//2);time.sleep(0 if runner else PAUSE);continue
        got={r[name]:r for r in answer["rows"]};rows.update(got);cut=set(answer.get("truncated") or []);before=len(left)
        for c in cut:rows.pop(c,None)
        left=[x for x in left if x not in got]+[c for c in cut if stuck==0];stuck=0 if len(left)<before else stuck+1
    if partly:return list(rows.values()),left
    if left:raise Incomplete(f"{machine} {verb}: {len(left)} of {len(set(items))} without answer{dead}, first {left[:3]}")
    return list(rows.values())
