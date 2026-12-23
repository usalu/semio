"""🧺️ Builds stage-check-all, one cumulative stage for `repo land check` only, from the prepared stages (three-way merge where two write one file)."""
import json,os,shutil,subprocess,hashlib,sys
# Arguments: [output-name stage...]; without them the stage of all prepared stages.
D=os.path.expanduser('~/.local/share/semio/cache-hits'); R='/Users/ueli/Documents/semio/'; NAME=sys.argv[1] if len(sys.argv)>1 else 'stage-check-all'; out=D+'/'+NAME
shutil.rmtree(out,ignore_errors=True); os.makedirs(out+'/tree'); os.makedirs(out+'/base')
bases={}; holder={}
for name in sys.argv[2:] or ['landfix','landsignal','landdryrun','compress','leases2','spoolpin','unitkey','cutoff']:
    tree=f'{D}/stage-{name}/tree'
    for r,_,fs in os.walk(tree):
        for f in fs:
            src=os.path.join(r,f); path=os.path.relpath(src,tree); dst=out+'/tree/'+path
            os.makedirs(os.path.dirname(dst),exist_ok=True)
            if path not in bases:
                live=R+path
                bases[path]=hashlib.sha256(open(live,'rb').read()).hexdigest() if os.path.exists(live) else None
                if bases[path]: shutil.copyfile(live,out+'/base/'+bases[path])
                shutil.copyfile(src,dst)
            else:
                stack={'leases2':'compress','landsignal':'landfix','unitkey':'spoolpin','landqueue':'landfix'}.get(name); earlier=f'{D}/stage-{stack}/tree/{path}'
                prior=earlier if stack and os.path.exists(earlier) else (out+'/base/'+bases[path] if bases[path] else '/dev/null')
                run=subprocess.run(['git','merge-file','-p',dst,prior,src],capture_output=True)
                if run.returncode: print('CONFLICT',run.returncode,name,path[-60:])
                open(dst,'wb').write(run.stdout); print('merged',name,path.split('📚️library/')[-1])
json.dump({'version':1,'id':NAME,'lane':'fleet-cache-hits','title':'combined check','bases':bases,'deletes':[]},open(out+'/stage.json','w'),ensure_ascii=False,indent=1)
print(len(bases),'files')
