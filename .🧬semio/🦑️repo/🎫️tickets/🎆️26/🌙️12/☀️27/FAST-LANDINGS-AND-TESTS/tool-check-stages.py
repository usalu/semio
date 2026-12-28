import json,os,shutil,subprocess,sys,time
S=os.path.expanduser('~/.local/share/semio/');M='/private/tmp/claude-501/s/543783218155/scratchpad/tc';W=os.path.realpath(os.path.expanduser('~/.l/fl-tool'));C='./🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🧰️tool-check/📜️script.ts'
low=['5a8-1-stage','b7-source-stage'];t0=time.time()
def run(name,layers,own):
    if time.time()-t0>95: print(name,'not run, time');return
    shutil.rmtree(M,ignore_errors=True)
    for l in layers: shutil.copytree(S+l+'/tree',M+'/tree',dirs_exist_ok=True)
    json.dump({"version":1,"id":"x","lane":"agent","title":"x","bases":{},"deletes":[]},open(M+'/stage.json','w'))
    p=[q for o in own for q in json.load(open(S+o+'/stage.json'))['bases']]
    r=subprocess.run(['nice','-n','5',os.path.expanduser('~/.bun/bin/bun'),C,'--language=en','--root','/Users/ueli/Documents/semio','--from',M,*p],cwd=W,capture_output=True,text=True)
    print('==',name,len(p),'files exit',r.returncode);print('\n'.join(x[:330] for x in r.stdout.strip().split('\n')[-9:]))
run('pool+clone',['stage-pool-stage','stage-clone-stage'],['stage-clone-stage'])
for s in ('rust-graph-stage','land-merge-stage','land-order-stage','journal-deaf-stage','split-tests-stage'): run(s,low+[s],[s])
run('land-circuit',low+['gate-submitted-stage','land-circuit-stage'],['land-circuit-stage'])
