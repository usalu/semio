import json,os,difflib,collections
root='/Users/ueli/Documents/semio/';st='/Volumes/semio-store/v1/blobs/';SP='/private/tmp/claude-501/s/786212554143/scratchpad/'
def blob(s):
    for p in(st+s[:2]+'/'+s,st+s[:2]+'/'+s[2:],st+s[:2]+'/'+s[2:4]+'/'+s):
        if os.path.isfile(p):return open(p,'rb').read()
W=json.load(open(SP+'wave.json'))
for o in sorted(W,key=lambda o:(o['written'],o['path'])):
    if 'staffage' not in o['path'] or o['by']=='g1-m05':continue
    a=open(root+o['path'],'rb').read().decode('utf8','ignore').splitlines();b=blob(o['good']).decode('utf8','ignore').splitlines()
    d=list(difflib.unified_diff(a,b,n=0,lineterm=''))
    mi=[x[1:].strip() for x in d if x[:1]=='-' and x[:3]!='---'];pl=[x[1:].strip() for x in d if x[:1]=='+' and x[:3]!='+++']
    ex=next((x for x in mi if x),'')[:75];ey=next((x for x in pl if x),'')[:75]
    print(o['written'][3:],f"live-only {len(mi)} other-only {len(pl)} ({o['goodBy']} {o['goodAt'][3:]})",o['path'][len('🎓️teaching/🏛️architecture/🧍️staffage/'):][-62:],'|L:',ex,'|O:',ey)
