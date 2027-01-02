"""📦️ Lists every package manifest that the Cargo.toml files below one folder name, as a member or by path, and that live lacks; with a Mac's name also whether that Mac has it and since when. Changes nothing. Usage, from the checkout root: python3 -I crates-absent.py <folder> [g1-mNN]"""
import os,re,sys,time
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import ask_mac
root=sys.argv[1].rstrip('/');mac=sys.argv[2] if len(sys.argv)>2 else None;need={}
if not os.path.isdir(root):sys.exit('no such folder: '+root)
for d,s,n in os.walk(root):
    s[:]=[x for x in s if x not in('target','node_modules','.cache')]
    if 'Cargo.toml' not in n:continue
    t=open(d+'/Cargo.toml',encoding='utf8').read();L=[x for x in re.findall(r'path\s*=\s*"([^"]+)"',t) if not x.endswith('.rs')]
    for m in re.finditer(r'(?:^|\n)members\s*=\s*\[(.*?)\]',t,re.S):L+=re.findall(r'"([^"*]+)"',m[1])
    for x in L:
        p=os.path.normpath(d+'/'+x+'/Cargo.toml')
        if not os.path.exists(p):need.setdefault(p,set()).add(d)
has=ask_mac.read(mac,list(need)) if mac and need else {}
for p in sorted(need):print(p+('\t'+(time.strftime('%d. %T',time.localtime(has[p]['mtimeMs']/1000)) if has.get(p) else 'NOT THERE') if mac else ''))
print(len(need),'absent',file=sys.stderr)
