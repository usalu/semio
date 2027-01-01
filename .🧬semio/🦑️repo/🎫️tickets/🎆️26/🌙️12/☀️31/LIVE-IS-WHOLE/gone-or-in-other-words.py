"""🔍️ For sendings built on an older text: of the lines they took and live lacks, which NAMES (functions, types, constants, titles of tests, words in quotes) stand nowhere on live in the file or its folder (two levels). A help for the person who reads, no judgement: a name that is there may mean another thing, a name that is gone may have been renamed. Reads the store and the folder of each file. Usage, from the checkout root: python3 -I gone-or-in-other-words.py <list of built-on-older.py> <word in the rows|-> <from day.month>…"""
import collections,importlib.util as iu,os,re,sys
W=os.path.expanduser("~/.local/share/semio/change-sets-work/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/");V="/Users/Shared/semio-store/v1/blobs/";C=collections.Counter
raw=lambda b:[l.strip() for l in b.decode("utf8","replace").split("\n")];key=lambda L:C(l for l in L if len(l)>3)
def blob(part):
    d=V+part[:2];n=next((x for x in os.listdir(d) if x.startswith(part)),None) if os.path.isdir(d) else None
    return raw(open(d+"/"+n,"rb").read()) if n else None
NAME=re.compile(r'(?:function\*?|fn|const|let|type|interface|struct|enum|class|trait|mod)\s+([A-Za-z_]\w{3,})|(?:test|it|describe)\(\s*["\x60]([^"\x60]{6,})|"([^"]{8,})"|\b([a-z]+[A-Z]\w{5,}|[a-z]{3,}_[a-z_]{4,})\b')
for l in open(sys.argv[1],encoding="utf8"):
    m=re.match(r"(\S+ \S+) (g1-\w+) took (\d+) of (\d+) lines that (g1-\w+) had added (\S+),.*base (\w+), built on (\w+), sent (\w+) \| (.*)",l)
    if not m or sys.argv[2]!="-" and sys.argv[2] not in l or not any(d in m[1][:6] for d in sys.argv[3:]) or m[2]=="g1-server":continue
    at,by,_,_,of,when,b,o,s,p=m.groups();B,O,S=blob(b),blob(o),blob(s)
    if None in(B,O,S):print("##",at,p[-70:],"text not in the store");continue
    live=raw(open(p,"rb").read()) if os.path.isfile(p) else [];miss=(key(B)-key(O))-key(S)-key(live);lines=[x for x in dict.fromkeys(B) if x in miss];around="\n".join(live)
    for d in {os.path.dirname(p),os.path.dirname(os.path.dirname(p))}:
        if os.path.isdir(d):
            for f in os.listdir(d)[:60]:
                if os.path.isfile(d+"/"+f) and os.path.getsize(d+"/"+f)<400000:around+="\n"+open(d+"/"+f,encoding="utf8",errors="replace").read()
    N=list(dict.fromkeys(next(g for g in x if g) for y in lines for x in NAME.findall(y)));gone=[x for x in N if x not in around];print(f"## {at} {by} took of {of} (came {when}) | {len(lines)} lines missing | names gone {len(gone)} of {len(N)} | {'' if live else 'FILE NOT ON LIVE | '}{p[-100:]}\n    gone:",gone[:22])
