import subprocess,sys,json,os,re,itertools
exec(open('inv.py').read().split("res=[]")[0])
S='/private/tmp/claude-501/s/630522798485/scratchpad';C=S+'/slot'
A=['replica-test-isolation','module-hold-rust','hub-loss-rust-vector','twin-required','compliance-twins-and-string-lengths','twin-cases-wirejson','python-host-bytecode','schema-scope-units','test-registration-inline-modules','sealed-verdict-judges','managed-tool-wait']
B=['capacity-second-build-live-batch']
def git(*a):
    return subprocess.run(['git','-c','core.quotePath=false','apply']+list(a),cwd=C,capture_output=True,text=True)
def apply(n,rev=False):
    f=f'{T}/{n}.patch'
    for flags in ([],['--recount'],['-C1','--recount']):
        r=git(*flags,*(['-R'] if rev else []),f)
        if r.returncode==0: return ' '.join(flags) or 'clean'
    return 'FAIL '+r.stderr[:300]
if __name__=='__main__':
    if sys.argv[1]=='apply':
        for n in A+B: print(n,apply(n))
    elif sys.argv[1]=='revert':
        for n in reversed(A+B): print(n,apply(n,True))
    else:
        files={n:paths(f'{T}/{n}.patch') for n in A+B}
        for a,b in itertools.combinations(A+B,2):
            s=set(files[a])&set(files[b])
            if s: print(a,'<->',b,[x.split('/')[-3:] for x in s])
        json.dump(files,open(S+'/slotfiles.json','w'),ensure_ascii=False)
