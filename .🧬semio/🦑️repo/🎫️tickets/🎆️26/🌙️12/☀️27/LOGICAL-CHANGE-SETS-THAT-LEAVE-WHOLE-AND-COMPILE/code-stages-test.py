"""🧪️ whole(): keeps linked files together, lets a file wait whose import nobody has, and all that need it."""
import os,tempfile
ns={};exec(open(os.path.expanduser('~/.local/share/semio/code-stages.py')).read(),ns);R=tempfile.mkdtemp()+'/';os.makedirs(R+'a');open(R+'a/live.ts','w').write('')
i=lambda *q:''.join(f'import {{x}} from "{s}";\n' for s in q).encode()
X={'a/one.ts':i('./two.ts','./live.ts'),'a/two.ts':b'export const x=1;','a/three.ts':i('./steep.ts'),'a/four.ts':i('./three.ts'),'a/data.json':b'{}'}
s,l=ns['whole'](X,list(X),R);assert sorted(map(sorted,s))==[['a/data.json'],['a/one.ts','a/two.ts']],s;assert set(l)=={'a/three.ts','a/four.ts'},l
X['a/steep.ts']=b'';s,l=ns['whole'](X,list(X),R);assert not l and ['a/four.ts','a/steep.ts','a/three.ts'] in list(map(sorted,s))
assert [len(p) for p in ns['packs']([[1]*40,[1]*30,[1]*30])]==[40,60];print('3 pass')
