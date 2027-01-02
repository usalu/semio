"""📦️ Unsent changed Cargo.toml on the running Macs, with the crates they add, and whether a Rust source beside them uses such a crate on live already; then that crate cannot compile on live. Takes the paths from worker-readiness' record and reads every text anew. Sees only sources at the top of the crate's folder. Usage, from the checkout root: python3 -I unsent-manifests.py"""
import glob,os,re,sys,time
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import ask_mac
S=os.path.expanduser('~/.local/share/semio/own-texts-record/');names=lambda t:set(re.findall(r'^(semio[\w-]+)(?:\.workspace)?\s*=',t,re.M))
for m in('m01','m07','m10','m14','m15','m16','m18','m21'):
    P=[r[0] for l in open(S+'g1-'+m+'.tsv',encoding='utf8') if len(r:=l.rstrip('\n').split('\t'))>4 and r[0].endswith('Cargo.toml') and r[4].startswith('secured') and 'changed' in r[4] and '🎫️tickets' not in r[0] and os.path.isfile(r[0])]
    for p,r in ask_mac.read('g1-'+m,P).items():
        l=open(p,encoding='utf8').read()
        if not r or l==(o:=r['data'].decode()):continue
        new=names(o)-names(l);d=os.path.dirname(p).split('/📦️packages')[0];T=[open(f,encoding='utf8',errors='replace').read() for f in glob.glob(d+'/*.rs')];use=sorted(n for n in new if any(re.search(r'\b'+n.replace('-','_')+r'\b',t) for t in T))
        print('SHUT  ' if use else '      ',m,time.strftime('%d. %H:%M',time.localtime(r['mtimeMs']/1000)),'adds',sorted(new) or '-','| used on live already:',use or '-','|',p)
