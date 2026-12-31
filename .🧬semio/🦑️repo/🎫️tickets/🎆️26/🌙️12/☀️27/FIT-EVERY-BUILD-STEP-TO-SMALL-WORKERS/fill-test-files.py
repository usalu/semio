"""🧺️ Copies into a carried source folder every file of live that the Rust files below one folder name as a relative path and that is missing there. usage, from the checkout root: fill-test-files.py <source folder> <folder of the checkout>"""
import os,re,shutil,sys
O,B=sys.argv[1],sys.argv[2];R=os.getcwd()+'/'
def missing():
    miss=set()
    for a,_,f in os.walk(O+'/'+B):
        for x in f:
            if not x.endswith('.rs'):continue
            t=open(a+'/'+x,encoding='utf8').read();d=os.path.relpath(a,O)
            for p in re.findall(r'"((?:\.\./|\.🧬|🧰️|🛤️|⚡️|🏗️)[^"\n{}]*\.(?:json|py|jsonl|toml|ts))"',t):
                for b in [d]+[os.path.normpath(os.path.join(B,*(['..']*i))) for i in range(5)]+['']:
                    q=os.path.normpath(os.path.join(b,p))
                    if os.path.isfile(R+q) and not os.path.isfile(O+'/'+q):miss.add(q)
    return miss
m=missing()
for q in m:os.makedirs(os.path.dirname(O+'/'+q),exist_ok=True);shutil.copyfile(R+q,O+'/'+q)
print('copied',len(m),'left',len(missing()))
