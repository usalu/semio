"""🙈️ Laws of BOUNDED_NO_READ in `bounded.py`: a copy with links into live cannot read a closed file by any way, Bun fails loudly instead of loading it, the copy's own file of the same name and live's other files can be read. Usage: python3 -I bounded-no-read-test.py"""
import functools,glob,os,subprocess,sys,tempfile
print=functools.partial(print,flush=True);B=os.path.join(os.path.dirname(os.path.abspath(__file__)),'bounded.py');P=sys.executable
def run(command,**more):
    r=subprocess.run([P,'-I',B,'--memory=400','--minutes=1','--',*command],env={**os.environ,'BOUNDED_BOOKED':'400','BUN_RUNTIME_TRANSPILER_CACHE_PATH':'0',**more},capture_output=True,text=True);return r.returncode,r.stdout+r.stderr
if sys.platform!='darwin':
    assert run(['true'],BOUNDED_NO_READ='/etc/hosts')[0]==2;print('ok refused where it is not possible');sys.exit(0)
bun=sorted(glob.glob(os.path.expanduser('~/Library/Caches/semio/runtimes/bun/*/bun')))[0]
def put(p,t):os.makedirs(os.path.dirname(p),exist_ok=True);open(p,'w').write(t)
with tempfile.TemporaryDirectory() as t:
    t=os.path.realpath(t);live,copy=t+'/Live ü',t+'/copy';closed=live+'/lib/a.ts'
    put(closed,'export const text="live";\n');put(live+'/lib/other.ts','export const other=1;\n');put(live+'/lib/user.ts','import {text} from "./a.ts";\nconsole.log("GOT "+text);\n')
    put(copy+'/own/a.ts','export const text="stage";\n');put(copy+'/own/user.ts','import {text} from "./a.ts";\nconsole.log("GOT "+text);\n');os.symlink(live+'/lib',copy+'/lib')
    put(copy+'/direct.ts',f'import {{text}} from {closed!r};\nconsole.log("GOT "+text);\n'.replace("'",'"'));put(copy+'/computed.ts','const name="a";const {text}=await import("./lib/"+name+".ts");console.log("GOT "+text);\n')
    b=f'"{bun}"';ways={'a direct import':b+' direct.ts','a linked folder':b+' lib/user.ts','a path put together':b+' computed.ts','cat':'cat lib/a.ts','the real path':f'cat "{closed}"','a started python':f'"{P}" -c "print(open(\'lib/a.ts\').read())"','a detached child':f'"{P}" -c \'import subprocess,sys;sys.exit(subprocess.Popen(["cat","lib/a.ts"],start_new_session=True).wait())\'','a copy of it':'cp lib/a.ts mine.ts','a clone of it':'cp -c lib/a.ts mine2.ts','a new link to it':'ln -s lib/a.ts l.ts; cat l.ts','a new hard link to it':f'ln "{closed}" h.ts && cat h.ts'}
    script=t+'/ways.sh';write=lambda rows:open(script,'w').write(''.join(f'(cd "{copy}" && {way}) >"{t}/out" 2>&1; echo "WAY $? $(grep -c -e live "{t}/out" | tr -d " ") {name}"\n' for name,way in rows.items()))
    read=lambda said:{l.split(' ',3)[3]:l.split(' ',3)[1:3] for l in said.split('\n') if l.startswith('WAY ')}
    write(ways);c,said=run(['sh',script],BOUNDED_NO_READ=closed+':'+live+'/lib/new.ts');rows=read(said);assert set(rows)==set(ways),said
    assert not [n for n,(code,_) in rows.items() if code=='0'],rows;assert 'not there, nothing to close for reading: '+live+'/lib/new.ts' in said,said
    print('ok a closed file is read in no way:',', '.join(ways));print('ok a file that is not there is allowed and named')
    for f in('mine.ts','mine2.ts'):
        assert not os.path.exists(copy+'/'+f) or 'live' not in open(copy+'/'+f).read(),f
    write({'its own file of the same name':b+' own/user.ts | grep "GOT stage"',"live's other file":'cat lib/other.ts','the name stays visible':'ls lib/a.ts'});rows=read(run(['sh',script],BOUNDED_NO_READ=closed)[1]);assert len(rows)==3 and all(code=='0' for code,_ in rows.values()),rows;print('ok still possible:',', '.join(rows))
    other=next(o for o in(t+'/live Ü/LIB/A.ts',live+'/lib/../lib/a.ts') if os.path.isfile(o));assert run(['cat',closed],BOUNDED_NO_READ=other)[0]!=0;print('ok closed under another spelling of its name')
    c,o=run([bun,copy+'/lib/user.ts']);assert c==0 and 'GOT live' in o,(c,o);print('ok without the lock the same import does get the text of live')
    c,o=run(['sh','-c',f': > "{t}/ran"'],BOUNDED_NO_READ=live+'/lib');assert c==2 and not os.path.exists(t+'/ran');print('ok a folder is refused before anything runs')
