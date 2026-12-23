"""🔬️ Follows every module and include of the web engines in the frozen copy and compares exactly those files with the fixed commit.
Usage: python3 -I exact.py [--write]"""
import collections, json, os, re, subprocess, sys
O='/Users/ueli/.l/3f08/st-agent-581eb8';L='/Users/ueli/Documents/semio';S='/private/tmp/claude-501/s/289452926649/scratchpad'
import glob
T=glob.glob(L+'/.🧬semio/*/*/*26/*12/*04/GET-CAD-PLUGIN-WORKING-END-TO-END')[0]
src=open(S+'/surface.py').read();exec(src[src.index('def man'):src.index("root=O+")])
E={'surface':'🧰️framework/🔨️modules/🗺️surface/🧩️component','editor':'🧰️framework/🔨️modules/✍️editor/🧩️component','node graph':'🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️component','spatial':'✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧩️component'}
base={l.split('\t',1)[1]:l.split()[2] for l in subprocess.run(['git','-C',L,'-c','core.quotepath=false','--no-optional-locks','ls-tree','-r','a654c062'],capture_output=True).stdout.decode().split('\n') if '\t' in l}
guard=set(json.load(open(os.path.expanduser('~/.cache/semio-cad-ours/index.json'))))
P=lambda x:x if isinstance(x,str) else x.get('path','')
staged=set()
for n in('consistent-stage.json','web-stage.json'):
    j=json.load(open(T+'/'+n));staged|={P(x) for x in j['ours']}|{P(x) for x in j['staged']}
stage=S+'/st/tree/'
use=collections.defaultdict(set)
for n,r in E.items():
    seen={};st=[O+'/'+r+'/📦️packages/🦀️rust'];vis=set()
    while st:
        d=st.pop()
        if d in seen: continue
        m=man(d);seen[d]=m and m[0];vis.add(d+'/Cargo.toml')
        if m: st+=[p for p,_ in m[1]]
    q=[v for v in seen.values() if v]
    while q:
        f=q.pop()
        if f in vis or not os.path.isfile(f): continue
        vis.add(f)
        if not f.endswith('.rs'): continue
        t=open(f,errors='replace').read();t=re.sub(r'#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;','',t)
        d=os.path.dirname(f)
        q+=[os.path.normpath(d+'/'+(a or b)) for a,b in re.findall(r'(?:#\[path\s*=\s*"([^"]+)"\]|include(?:_str|_bytes)?!\(\s*"([^"]+)")',t)]
    for f in vis: use[f[len(O)+1:]].add(n)
chk=[p for p in use if p in base and os.path.isfile(O+'/'+p)]
h=dict(zip(chk,subprocess.run(['git','hash-object','--stdin-paths'],cwd=L,input='\n'.join(O+'/'+p for p in chk).encode()+b'\n',capture_output=True).stdout.decode().split()))
diff=[p for p in chk if h[p]!=base[p]];ours=[p for p in diff if p in guard or p in staged or os.path.isfile(stage+p)];sel=[p for p in diff if p not in ours]
print('compiled files',len(use),'differ',len(diff),'ours or staged',len(ours),'to set back',len(sel))
for p in sel: print('  ',sorted(use[p]),p[-105:])
if '--write' in sys.argv:
    for p in sel:
        b=subprocess.run(['git','-C',L,'--no-optional-locks','cat-file','blob',base[p]],capture_output=True,check=True).stdout
        open(O+'/'+p+'.tmp-freeze','wb').write(b);os.replace(O+'/'+p+'.tmp-freeze',O+'/'+p)
    j=T+'/frozen-for-browser.json';json.dump(sorted(set(json.load(open(j)))|set(sel)),open(j,'w'),ensure_ascii=False,indent=1);print('written',len(sel))
