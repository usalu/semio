#!/usr/bin/env python3
"""📖️ approved.py <stage>...: whether the coordinating session itself has entered this stage with its present sum in its approved.txt, read only. Since 2 January 2027, 07:30, no yes for a new sum counts at second hand: at 07:16 a stage had landed on words that were no yes yet.
@see who-stands-for-it.py"""
import os,subprocess,sys
A="/private/tmp/claude-501/s/858292170692/scratchpad/approved.txt";T=os.path.dirname(os.path.abspath(__file__))
def line(text,name,sum_):
    """🔎️ The last line `<name> <first 16 signs of the sum>…` of this stage, when it names this very sum and is not struck out."""
    hit=[l for l in text.split("\n") if l.lstrip("# ").split(" ")[0]==name];return hit[-1] if hit and not hit[-1].lstrip().startswith("#") and len(hit[-1].split())>1 and sum_.startswith(hit[-1].split()[1]) and len(hit[-1].split()[1])>=16 else None
if __name__=="__main__":
    if sys.argv[1:]==["test"]:x="ab12"*16;assert line("a "+x[:16],"a",x) and line("a "+"0"*16+"\na "+x[:16]+" why","a",x) and line("a "+x[:16]+"\na "+"0"*16,"a",x) is None and line("# a "+x[:16],"a",x) is None and line("ab "+x[:16],"a",x) is None and line("a "+x[:8],"a",x) is None;print("all good");sys.exit()
    t=open(A,encoding="utf8").read();bad=0
    for n in sys.argv[1:]:
        s=subprocess.run([sys.executable,"-I",T+"/stage-sum.py",n],capture_output=True,text=True).stdout.split(" ")[0];l=line(t,n[:-6] if n.endswith("-stage") else n,s) if len(s)==64 else None;bad|=l is None;print("ENTERED" if l else "NOT ENTERED",n,s[:16],"|",(l or "")[:160])
    sys.exit(bad)
