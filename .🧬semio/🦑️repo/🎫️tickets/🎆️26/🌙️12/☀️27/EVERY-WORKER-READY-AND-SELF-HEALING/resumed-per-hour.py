"""⏯️ Counts how often the sync of a Mac noted "resumed", by cause, in the piece of its service log that the mesh verb `log` shows, with the time this piece covers; a piece under half an hour is marked as weak. Reads only. Usage: resumed-per-hour.py [<m01> …] | test"""
import collections,datetime,json,os,re,subprocess,sys,time
def count(lines):
    """🔢️ (hours covered, {cause: number}) of the lines of one service log."""
    at=[datetime.datetime.fromisoformat(m[1]) for m in (re.match(r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)",x) for x in lines) if m]
    return ((max(at)-min(at)).total_seconds()/3600 if at else 0.0),dict(collections.Counter((re.search(r"resumed \((\w+)\)",x) or [0,"?"])[1] for x in lines if '"event":"resumed"' in x))
def lines(m):
    """📜️ The lines of the service log of one Mac, or None without an answer."""
    q=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"log","--json"],capture_output=True,text=True,env={**os.environ,"SEMIO_LANGUAGE":"en"}).stdout
    try:r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]
    except (ValueError,KeyError):return None
    return [str(x) for f in r["files"] if f["name"]=="service" for x in f.get("tail") or []]
def test():
    """🧪️ Two causes in two hours, and an empty piece."""
    r='2027-01-01T1%d:00:00.000Z {"en":"The replica resumed (%s): files","event":"resumed"}';assert count([r%(0,"gap"),r%(1,"gap"),r%(2,"watcher"),"no time"])==(2.0,{"gap":2,"watcher":1}) and count([])==(0.0,{});print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test();sys.exit(0)
    for m in sys.argv[1:] or ["m01","m07","m10","m14","m15","m16","m18","m21"]:
        x=lines(m)
        if x is None:print(time.strftime("%d.%m. %T"),m,"no answer",flush=True);continue
        h,c=count(x);print(time.strftime("%d.%m. %T"),m,f"covers {h:.2f} h","weak" if h<.5 else "",c or "none",{k:round(v/h,1) for k,v in c.items()} if h else "","per hour",flush=True)
