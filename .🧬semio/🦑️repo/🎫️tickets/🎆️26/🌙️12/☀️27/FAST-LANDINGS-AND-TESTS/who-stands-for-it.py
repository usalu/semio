#!/usr/bin/env python3
"""🖋️ who-stands-for-it.py <stage> | approve <stage> "<who, when, or standing yes with the rule's name>" | test: who laid a stage and who approved it, and its landing flags, from stage.json; the landing tool writes them into rollback.json. The checksum does not cover them, so each last look prints them. From 2 January 2027, 9:00, no lift without both; a way back and an opening stage are only noted. `approvedBy` is written by the last look, never by who laid the stage (coordinating session, 1 January 2027, 18:39). A stage whose `ownTextsReason` passes the stop for other people's own texts goes only on a single yes of the coordinating session, never on a standing one, at any hour (19:10): whoever lays it can write that field."""
import json,os,re,subprocess,sys,time
S=os.path.expanduser("~/.local/share/semio/");FROM="2027-01-02 09:00"
def lacks(name,d,now):
    """⚖️ What is missing, and whether that stops the lift."""
    out=[k for k in("laidBy","approvedBy") if not str(d.get(k) or "").strip()]
    if str(d.get("ownTextsReason") or "").strip() and not str(d.get("approvedBy") or "").startswith("coordinating session"):return [*out,"a single yes for passing own texts"],True
    return out,bool(out) and now>=FROM and "way-back" not in name and "left-behind-opens-" not in name
def other_sum(words,sum_):
    """🧾️ Whether an approval names sums and none of them is the stage's: the yes was for an earlier text (a stage laid anew may bring the old line along, 2 January 2027, 03:12)."""
    named=re.findall(r"(?<![0-9a-f])[0-9a-f]{16,64}(?![0-9a-f])",str(words or ""));return bool(named) and not any(sum_.startswith(x) for x in named)
def approve(f,words):
    d=json.load(open(f,encoding="utf8"));d["approvedBy"]=words;json.dump(d,open(f+".n","w",encoding="utf8"),ensure_ascii=False,indent=1);os.replace(f+".n",f)
def test():
    import tempfile
    x="ab12"*16;assert other_sum("coordinating session, 1:11, "+"0"*16,x) and not other_sum("yes, "+x[:16],x) and not other_sum("yes, "+x,x) and not other_sum("standing yes: new files, 2027-01-02 03:00",x) and not other_sum(None,x)
    a={"laidBy":"x","approvedBy":"y"};assert lacks("s",a,"2027-01-03 00:00")==([],False) and lacks("s",{},"2027-01-01 20:00")==(["laidBy","approvedBy"],False) and lacks("s",{"laidBy":"x","approvedBy":" "},"2027-01-02 09:00")==(["approvedBy"],True) and not lacks("door-way-back-1",{},"2027-01-03 00:00")[1] and not lacks("left-behind-opens-x",{},"2027-01-03 00:00")[1]
    r={"laidBy":"x","ownTextsReason":"mine"};assert all(lacks(n,{**r,"approvedBy":y},"2027-01-01 20:00")[1] for n in("s","way-back-1") for y in("","standing yes: z")) and lacks("s",{**r,"approvedBy":"coordinating session, 18:55"},"2027-01-03 00:00")==([],False)
    with tempfile.TemporaryDirectory() as t:
        f=t+"/stage.json";json.dump({"bases":{"🧪️":None}},open(f,"w"));approve(f,"z");assert json.load(open(f,encoding="utf8"))=={"bases":{"🧪️":None},"approvedBy":"z"}
    print("passes")
def main(words):
    if words[0]=="approve":approve(S+words[1]+"/stage.json",words[2]);words=words[1:]
    d=json.load(open(S+words[0]+"/stage.json",encoding="utf8"));gap,stop=lacks(words[0],d,time.strftime("%Y-%m-%d %H:%M"))
    if other_sum(d.get("approvedBy"),subprocess.run([sys.executable,"-I",os.path.join(os.path.dirname(os.path.abspath(__file__)),"stage-sum.py"),words[0]],capture_output=True,text=True).stdout.split(" ")[0]):gap,stop=[*gap,"the approval is for another sum"],True
    print("WHO",words[0],"| laid by:",d.get("laidBy") or "NOT SAID","| approved by:",d.get("approvedBy") or "NOT SAID","| flags:"," ".join(d.get("landingFlags") or []) or "none",*(["| OWN TEXTS PASSED BY A REASON:",str(d["ownTextsReason"])[:200]] if d.get("ownTextsReason") else []),*(["| READ AND JOINED, own texts replaced:",len(d["readAndJoined"].get("texts") or []) or "by list "+str(d["readAndJoined"].get("list"))] if isinstance(d.get("readAndJoined"),dict) else []),*(["| STOPS:",", ".join(gap)] if stop else []));return 1 if stop else 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[1:]) if sys.argv[1:] else __doc__)
