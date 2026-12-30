"""🔒️ Laws of BOUNDED_NO_WRITE in `bounded.py`: a copy with a link into a closed folder cannot change that folder by any way, its own files and the open part work, and a call that would protect nothing does not run. No memory to speak of. Usage: python3 -I bounded-no-write-test.py"""
import functools,hashlib,os,subprocess,sys,tempfile
print=functools.partial(print,flush=True)
B=os.path.join(os.path.dirname(os.path.abspath(__file__)),'bounded.py');P=sys.executable
def run(command,**more):
    r=subprocess.run([P,'-I',B,'--memory=300','--minutes=1','--',*command],env={**os.environ,'BOUNDED_BOOKED':'300',**more},capture_output=True,text=True);return r.returncode,r.stdout+r.stderr
if sys.platform!='darwin':
    assert run(['true'],BOUNDED_NO_WRITE='/tmp')[0]==2;print('ok refused where it is not possible');sys.exit(0)
def state(folder):
    rows=[]
    for a,ds,fs in sorted(os.walk(folder)):
        for n in sorted(ds+fs):p=os.path.join(a,n);s=os.lstat(p);rows.append((p,s.st_ino,s.st_mode,s.st_mtime_ns,hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else ''))
    return rows
with tempfile.TemporaryDirectory() as t:
    live,copy=t+'/Live ü',t+'/copy';os.makedirs(live+'/f/sub');os.makedirs(live+'/.cache');os.makedirs(copy);open(live+'/f/a.txt','w').write('a');os.symlink(live+'/f',copy+'/f');before=state(live+'/f')
    lock={'BOUNDED_NO_WRITE':live,'BOUNDED_WRITE_STILL':live+'/.cache'};ways={'write':'echo b > f/a.txt','append':'echo b >> f/a.txt','create':': > f/new','a folder':'mkdir f/new','delete':'rm -f f/a.txt; test ! -e f/a.txt','rename inside':'mv f/a.txt f/b.txt','rename out':'mv f/a.txt own-a','rename in':'echo x > own; mv own f/own','rename the folder':f'mv "{live}" "{live}-2"','rights':'chmod 600 f/a.txt','time':'touch f/a.txt','a tree':'rm -rf f/sub; test ! -e f/sub','the real path':f'echo b > "{live}/f/a.txt"','a hard link in':'echo x > own2; ln own2 f/own2','detached':f'"{P}" -c \'import subprocess,sys;sys.exit(subprocess.Popen(["sh","-c","echo b > f/a.txt"],start_new_session=True).wait())\''}
    script=t+'/ways.sh';open(script,'w').write(''.join(f'(cd "{copy}" && {way}) 2>/dev/null; echo "WAY $? {name}"\n' for name,way in ways.items()))
    c,said=run(['sh',script],**lock);codes=dict(l[4:].split(' ',1)[::-1] for l in said.split('\n') if l.startswith('WAY '));assert set(codes)==set(ways),said
    assert not [n for n,v in codes.items() if v=='0'],codes;assert state(live+'/f')==before,'the closed folder changed'
    print('ok nothing reaches the closed folder:',', '.join(ways))
    other=next(o for o in (t+'/live Ü',t+'/LIVE u\u0308',copy+'/../Live ü') if os.path.isdir(o));assert run(['sh','-c',f'echo b > "{live}/f/a.txt"'],BOUNDED_NO_WRITE=other)[0]!=0 and state(live+'/f')==before,other
    print('ok closed under another spelling of its name')
    assert run(['sh','-c',f'cd "{copy}" && echo x > mine && mv mine mine2 && rm mine2 && cat f/a.txt && echo r > "{live}/.cache/r"'],**lock)[0]==0 and os.path.isfile(live+'/.cache/r');print('ok the copy, reading and the open part work')
    assert run(['sh','-c',f'cd "{copy}" && echo b > f/a.txt'])[0]==0 and state(live+'/f')!=before;print('ok without the lock the same way does reach it')
    for name,bad in {'a closed folder that is not there':{'BOUNDED_NO_WRITE':t+'/gone'},'an exception that opens all again':{'BOUNDED_NO_WRITE':live,'BOUNDED_WRITE_STILL':t},'the closed folder itself as exception':{'BOUNDED_NO_WRITE':live,'BOUNDED_WRITE_STILL':live},'an exception alone':{'BOUNDED_WRITE_STILL':live}}.items():
        c,o=run(['sh','-c',f': > "{t}/ran"'],**bad);assert c==2 and not os.path.exists(t+'/ran'),(name,c,o)
    print('ok a call that protects nothing does not run')
