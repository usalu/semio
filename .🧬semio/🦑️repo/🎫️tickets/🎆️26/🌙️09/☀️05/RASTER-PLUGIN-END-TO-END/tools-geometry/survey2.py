import pathlib,subprocess,time,re,datetime
since=pathlib.Path('staged-birth-missing-fields-on-l2n.patch').stat().st_mtime
froz=pathlib.Path('freeze-l2n-2026-12-24.py').read_text(encoding='utf-8')
for p in sorted(pathlib.Path('.').glob('*.patch'),key=lambda p:p.stat().st_mtime):
    if p.stat().st_mtime<since: continue
    def ap(*a): return subprocess.run(['git','apply','--check',*a,str(p.resolve())],cwd='/private/tmp/l2n',capture_output=True).returncode==0
    n=sum(1 for l in p.read_text(encoding='utf-8',errors='replace').splitlines() if l.startswith('+++ '))
    state='CLEAN' if ap() else ('applied' if ap('--reverse') else 'CONFLICT')
    print(time.strftime('%H:%M',time.localtime(p.stat().st_mtime)),n,state,'listed' if p.stem+'"' in froz or p.name in froz else '-',p.name)
