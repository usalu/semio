"""🧪️ Laws of `landing-notice.py` on an invented checkout: a landed path is told, another is not, an old note is forgotten, a hook tells once per session and never fails."""
import json,os,shutil,subprocess,sys,tempfile
D=os.path.realpath(tempfile.mkdtemp());P=os.path.join(os.path.dirname(os.path.abspath(__file__)),'landing-notice.py');N=D+'/root/.cache/f/landed-recent.json'
def go(*a,stdin=''):return subprocess.run([sys.executable,'-I',P,*a],input=stdin,env={**os.environ,'LANDING_NOTICE_ROOT':D+'/root','TMPDIR':D+'/tmp'},capture_output=True,text=True)
call=lambda path,session='a':json.dumps({'session_id':session,'hook_event_name':'PreToolUse','tool_name':'Edit','tool_input':{'file_path':path}})
try:
    os.makedirs(D+'/root/a');os.makedirs(D+'/tmp');os.makedirs(D+'/s');json.dump({'id':'x-stage','bases':{'a/ä🟦️.ts':'0','a/new.ts':None},'deletes':['a/gone.ts']},open(D+'/s/stage.json','w'))
    assert go('check','a/ä🟦️.ts').returncode==0;print('ok without a note')
    assert go('write',D+'/s').returncode==0
    for p in('a/ä🟦️.ts',D+'/root/a/ä🟦️.ts','a/gone.ts','a/new.ts'):r=go('check',p);assert r.returncode==1 and 'x-stage' in r.stdout and 'Landung' in r.stdout,(p,r)
    print('ok changed, deleted and new paths, relative and absolute');assert go('check','a/other.ts').returncode==0;print('ok another path')
    r=go('hook',stdin=call(D+'/root/a/new.ts'));assert 'x-stage' in json.loads(r.stdout)['hookSpecificOutput']['additionalContext'];assert go('hook',stdin=call(D+'/root/a/new.ts')).stdout=='';assert go('hook',stdin=call(D+'/root/a/new.ts','b')).stdout;print('ok once per session')
    for bad in('','{','[]','{"tool_input":{}}'):r=go('hook',stdin=bad);assert r.returncode==0 and not r.stdout and not r.stderr,(bad,r)
    print('ok a broken call is silent');n=json.load(open(N));[v.update(at=v['at']-1801) for v in n.values()];json.dump(n,open(N,'w'));assert go('check','a/new.ts').returncode==0;print('ok forgotten after 30 minutes')
    open(N,'w').write('{');assert go('check','a/new.ts').returncode==0 and go('write',D+'/s').returncode==0 and go('check','a/new.ts').returncode==1;print('ok a damaged note is replaced')
finally:shutil.rmtree(D)
