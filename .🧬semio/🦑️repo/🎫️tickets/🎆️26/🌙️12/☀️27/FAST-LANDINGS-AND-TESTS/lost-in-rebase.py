"""🕳️ Lines a landed change added or removed that a later stage's text does not carry, though its bases equal live. Usage: python3 -I lost-in-rebase.py <stage> <landed stage> <folder with the texts before it | base>"""
import difflib,json,os,sys
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/'
a,b,before=sys.argv[1:];A=json.load(open(S+a+'/stage.json'));B=json.load(open(S+b+'/stage.json'))
def read(p):
    try:return open(p,encoding='utf8').read()
    except (OSError,UnicodeDecodeError):return None
def old(p):
    if before!='base':return read(before+'/'+p)
    h=B['bases'][p];return read(S+b+'/base/'+h) if h else None
shared=[p for p in A['bases'] if p in B['bases']];bad=0
for p in shared:
    new=read(S+b+'/tree/'+p);live=read(R+p);mine=read(S+a+'/tree/'+p);was=old(p)
    if mine is None: print('deleted by',a,p[-80:]);continue
    if new is None: continue
    w=(was or '').split('\n');n=new.split('\n');m=set(mine.split('\n'))
    added=[l for l in n if l.strip() and l not in set(w)];gone=[l for l in w if l.strip() and l not in set(n)]
    miss=[l for l in added if l not in m];back=[l for l in gone if l in m]
    if miss or back: bad+=1;print(f"{'LOST ' if back and miss else 'check'} added {len(added)} missing {len(miss)} | removed {len(gone)} back {len(back)} | live is landed text {live==new} | {p[-95:]}")
print(len(shared),'shared,',bad,'to look at')
