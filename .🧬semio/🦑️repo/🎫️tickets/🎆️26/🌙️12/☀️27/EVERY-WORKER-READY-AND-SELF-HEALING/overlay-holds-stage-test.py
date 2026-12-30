"""🧪️ The verdicts of overlay-holds-stage.py on a small tree of its own: one case per exit code. Touches nothing outside a temporary folder."""
import contextlib,importlib.util,io,json,os,shutil,sys,tempfile,time
s=importlib.util.spec_from_file_location('check',os.path.dirname(os.path.abspath(__file__))+'/overlay-holds-stage.py');C=importlib.util.module_from_spec(s);s.loader.exec_module(C)
walk=C.files;C.files=lambda *a:(time.sleep(.15),walk(*a))[1]
def put(p,t): os.makedirs(os.path.dirname(p),exist_ok=True);open(p,'w').write(t)
def case(name,want,before='',during='',code=0,named=True):
    d=os.path.realpath(tempfile.mkdtemp())+'/';C.R=d+'live/'
    for top in('live/','over/'):
        for f in('a.ts','b.ts','node_modules/x.ts'): put(d+top+C.L+'/'+f,f)
    put(d+'over/'+C.L+'/a.ts','stage');put(d+'stage/tree/'+C.L+'/a.ts','stage');put(d+'stage/stage.json',json.dumps({'bases':{C.L+'/a.ts':'x'},'deletes':[]}));put(d+'over/'+C.L+'/node_modules/x.ts','other')
    v=f'L="{C.L}"; cd "{d}"; ';os.system(v+(before or 'true'));time.sleep(1.1)
    put(d+'run.sh',v+(f'echo "[stage] overlay {d}over (refreshed)"; ' if named else '')+f'sleep 0.3; {during.split("|")[0] or "true"}; sleep 0.3; echo "[stage] testing 1 file(s)"; {during.split("|")[1] if "|" in during else "true"}; sleep 0.5; exit {code}')
    sys.argv=['x',d+'stage','sh',d+'run.sh'];out=io.StringIO()
    with contextlib.redirect_stdout(out): got=C.main()
    shutil.rmtree(d);print('ok ' if got==want else 'WRONG',name,'exit',got,'expected',want)
    if got!=want: print(out.getvalue())
    return got==want
R=[case('right bytes, node_modules ignored',0),case('stage file not taken over',97,'echo old > "over/$L/a.ts"'),case('stale file beside the stage',97,'echo old > "over/$L/b.ts"'),case('file missing in the overlay',97,'rm "over/$L/b.ts"'),
   case('live moved after the overlay was taken',98,'','echo new > "live/$L/b.ts"|true'),case('new on live afterwards',98,'','echo new > "live/$L/c.ts"|true'),case('deleted on live afterwards',98,'','rm "live/$L/b.ts"|true'),
   case('stage file changed during the tests',97,'','true|sleep 0.2; echo z > "over/$L/a.ts"'),case('stale before the tests, then touched by a test',98,'echo old > "over/$L/b.ts"','true|sleep 0.1; touch "over/$L/b.ts"'),case('stale before the tests, rewritten late by the refresh',97,'echo old > "over/$L/b.ts"','cp "over/$L/b.ts" t; cp t "over/$L/b.ts"|true'),case('new file written by the run',98,'','true|sleep 0.1; echo n > "over/$L/n.ts"'),
   case('a red command keeps its code',3,code=3),case('no overlay named (ran on a worker)',97,named=False)]
print(sum(R),'of',len(R));sys.exit(not all(R))
