#!/usr/bin/env python3
"""💽️ disk-room.py [<stage>] | test: which sending Macs have room to receive. Below 2 GiB plus one percent of the disk today's sync lays no file there, only deletions (change-sets, 2 January 2027, 06:25): `repo` broke on g1-m01 and g1-m15 because a deletion arrived and the new texts did not. Asks each by the verb `status` (`diskFreeBytes`), all at once, 30 seconds. With a stage: exit 1 when the stage deletes a file while a sending Mac has 8 GiB or less, or does not say (coordinating session, 07:28; the switched-off ones do not count). Everything else passes, tools too, since there nothing of it arrives at all and the old set stays whole; the Mac is named as "no room, receives nothing" (coordinating session, 06:20).
@see macs.py, paused-only.py"""
import concurrent.futures as cf,json,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");ROOM=8*(1<<30)
def free(answer):
    """🔎️ The free bytes in a `status` answer, None when it does not say."""
    d=json.JSONDecoder()
    for k,c in enumerate(answer):
        if c!="{":continue
        try:x=d.raw_decode(answer[k:])[0]
        except ValueError:continue
        r=x.get("result") if isinstance(x,dict) else None
        if isinstance(r,dict) and isinstance(r.get("diskFreeBytes"),int):return r["diskFreeBytes"]
    return None
def ask(m):
    try:return free(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"status","--json","--language=en"],capture_output=True,timeout=30,cwd=L).stdout.decode(errors="replace"))
    except(OSError,subprocess.SubprocessError):return None
def judge(stage,room):
    """⚖️ The Macs that stop this stage: too full, or not saying."""
    return [m for m,b in room.items() if b is None or b<ROOM] if stage.get("deletes") else []
def test():
    assert free('x {"ok":true,"result":{"diskFreeBytes":7}} y')==7 and free("{}") is None and free("")is None;p={"bases":{"🧰️framework/🛍️products/💻️os/a.ts":None}};t={"bases":{"🧰️framework/🛍️products/🦑️repo/a.ts":"1"}};g={"bases":{"🧰️framework/🔨️modules/🏃️process/a.ts":"1"}};r={"m01":1e9,"m07":9e9,"m10":None}
    assert judge(p,r)==[] and judge(t,r)==[]==judge(g,r) and judge({**t,"deletes":["x"]},r)==["m01","m10"]==judge({**p,"deletes":["x"]},r) and judge({**t,"deletes":["x"]},{"m07":9e9})==[];print("all good")
def main(stage=None):
    import macs
    M=macs.to_ask([])
    with cf.ThreadPoolExecutor(len(M)) as e:room=dict(zip(M,e.map(ask,M)))
    full=[m for m,b in room.items() if b is None or b<ROOM];print(time.strftime("%T"),"free GB:",*[f"{m} {'?' if b is None else f'{b/1e9:.1f}'}" for m,b in room.items()],"| NO ROOM, RECEIVES NOTHING, or does not say:",*(full or ["nobody"]))
    if not stage:return 0
    bad=judge(json.load(open(S+stage+"/stage.json",encoding="utf8")),room);print("STOPS, the deletion would arrive without the rest on:" if bad else "deletes nothing that a Mac without room would miss",*bad);return 1 if bad else 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(*sys.argv[1:2]))
