import os,re,json,sys
os.chdir(os.path.expanduser(sys.argv[1]))
R="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
rd=lambda p:open(R+'/'+p,encoding='utf-8').read()
reg=re.findall(r'"([a-zA-Z0-9]+)" as "[a-z0-9-]+" =>.*?(cmd_\w+), (cmd_\w+);',rd('🦀️.rs'))
fx=json.load(open(R+'/🧪️tests/🎯️refresh-scope/🗂️fixtures/🔣️.json'))
have={c['command'] for c in fx['commands']}
bridge=rd('🔀️args-bridge/🦀️.rs'); man=rd('📋️manifest/🦀️.rs'); lab=''.join(rd(f'🗣️terminology/{d}/🦀️.rs') for d in os.listdir(R+'/🗣️terminology') if not d.endswith('.rs') and d!='🧪️tests')
print('commands',len(reg))
for c,l,ld in reg:
    miss=[n for n,ok in (('fixture',c in have),('bridge',f'"{c}"' in bridge),('manifest',f'"{c}"' in man),('label',re.search(rf'\b{l}:',lab)),('describe',re.search(rf'\b{ld}:',lab))) if not ok]
    if miss: print(c,miss)
print('fixture not in registry',sorted(have-{c for c,_,_ in reg}))
# labels with both languages
for m in re.finditer(r'(?m)^\s*(\w+):\s*(.*),?;?\s*$',lab):
    k,v=m.groups()
    q=re.findall(r'"(?:[^"\\]|\\.)*"',v)
    if q and len(q)<2: print('one-language?',k,v[:100])
keys=re.search(r'COMMAND_KEYBINDINGS[^=]*= &\[(.*?)\];',man,re.S)[1]
pairs=re.findall(r'\("([^"]+)", "([^"]+)"\)',keys)
import collections
print('bindings',len(pairs),'dup keys',[k for k,n in collections.Counter(k for k,_ in pairs).items() if n>1])
codes=re.findall(r'"(bim\.[\w.-]+)"',rd('📢️fault-notices/🦀️.rs'))
j=set(re.findall(r'"(bim\.[\w.-]+)"',rd('🧪️tests/📣️fault-notices/🔣️.json')))
print('notices',len(codes),'dup',[k for k,n in collections.Counter(codes).items() if n>1],'not in fixture',sorted(set(codes)-j),'fixture only',sorted(j-set(codes)))
keys_l=re.findall(r'(?m)^\s*(\w+):\s*"',lab)
print('duplicate labels',[k for k,n in collections.Counter(keys_l).items() if n>1])
# raised codes without notice
raised={}
for d,_,ns in os.walk(os.path.dirname(R)):
    for n in ns:
        if n.endswith('.rs') and '🧪️tests' not in d:
            for c in re.findall(r'Fault::(?:\w+)\(\s*"(bim\.[\w.-]+)"',open(d+'/'+n,encoding='utf-8').read()): raised.setdefault(c,d)
print('raised without notice',sorted(set(raised)-set(codes)))
