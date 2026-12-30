import re
from common import *
P='✏️s/🔌️plugins/'
consts={}
for p in files(ROOTS+['🧰️framework/🔨️modules/🛂️manifest']):
    for m in re.finditer(r'const\s+([A-Z0-9_]+)\s*:\s*&(?:\'static\s+)?str\s*=\s*"((?:[^"\\]|\\.)*)"',open(p).read()):
        consts.setdefault(m.group(1),set()).add(m.group(2))
def balanced(s,i):
    d=0;q=False;j=i
    while j<len(s):
        c=s[j]
        if q:
            if c=='\\': j+=2; continue
            if c=='"': q=False
        elif c=='"': q=True
        elif c=='(': d+=1
        elif c==')':
            d-=1
            if d==0: return s[i+1:j],j
        j+=1
    raise ValueError
def body(path,fn):
    s=open(S+'/'+path).read()
    i=s.index('fn '+fn+'(')
    k=s.index('{',i);d=0;q=False;j=k
    while True:
        c=s[j]
        if q:
            if c=='\\': j+=2; continue
            if c=='"': q=False
        elif c=='"': q=True
        elif c=='{': d+=1
        elif c=='}':
            d-=1
            if d==0: return s[k:j],line(s,k)
        j+=1
DECL_A=('action_with','mutation','view_action','shell_action')
DECL_C=('command','app_command','mutation_command','view_command','shell_command')
def ident(a):
    m=re.search(r'(?:"([^"]*)")|\b((?:[a-z_0-9]+::)*[A-Z][A-Z0-9_]{3,})\b',a)
    if not m: return None
    if m.group(1) is not None: return m.group(1)
    v=consts.get(m.group(2).split('::')[-1]); return sorted(v)[0] if v and len(v)==1 else '?'+m.group(2)
def analyze(name,parts,viewer):
    actions={};commands={};other=[];kb=[];refs=[];args=[]
    for path,fn in parts:
        s,l0=body(path,fn)
        pos=0
        for m in re.finditer(r'\.\s*(action_with|mutation|view_action|shell_action|command|app_command|mutation_command|view_command|shell_command|action_interactive_job|keybinding|window_kind_action_refs|action_args|command_args|action_destructive|action_describe|action_audience)\s*\(',s):
            if m.start()<pos: continue
            f=m.group(1);a,end=balanced(s,m.end()-1);pos=end;ln=l0+s.count('\n',0,m.start())
            if f in DECL_A or f in DECL_C:
                i=ident(a)
                if f=='command' and i is None: print(name,'UNPARSED command',ln,a[:80]); continue
                mig='migrated_command(' in a or 'Migrated' in a or 'resumable_framework' in a or re.search(r'^\s*(evaluation_command|generation3d_view_runtime_command)',a)
                d=actions if f in DECL_A else commands
                if i in d: print(name,'DUPLICATE',i,ln)
                if 'ActionKind::Mutation' in a or f in('mutation','mutation_command'):
                    if viewer: print(name,'VIEWER MUTATION',i,ln)
                d[i]=[bool(mig),ln]
            elif f=='action_interactive_job':
                i=ident(a)
                hit=[d for d in(actions,commands) if i in d]
                if not hit: print(name,'classify-before-declare/unknown',i,ln)
                for d in hit: d[i][0]='Migrated' in a
            elif f=='keybinding': 
                q=re.findall(r'"([^"]*)"',a); kb.append((q[0],q[1],ln))
            elif f=='window_kind_action_refs':
                refs+=[(x,ln) for x in re.findall(r'"([^"]*)"\.into\(\)',a)]
            else:
                i=ident(a); other.append((f,i,ln))
    for i,(mig,ln) in list(actions.items())+list(commands.items()):
        if not mig: print(name,'UNCLASSIFIED',i,ln)
    for i in set(actions)&set(commands): print(name,'ACTION+COMMAND',i)
    hist={'undo','redo','copy','cut','paste'}
    for k,a,ln in kb:
        if a not in actions and a not in commands: print(name,'keybinding undeclared-here',k,a,ln)
    for x,ln in refs:
        if x not in actions: print(name,'action_ref not an app action',x,ln)
    for f,i,ln in other:
        d={'action_args':actions,'command_args':commands}.get(f)
        if i not in actions and i not in commands: print(name,'noop',f,i,ln)
        elif d is not None and i not in d: print(name,'noop(kind mismatch)',f,i,ln)
    mig={i for d in(actions,commands) for i,v in d.items() if v[0]}
    return actions,commands,mig
G2=P+'🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/'
G3=P+'🌀️procedural/🗿️artifacts/🧊️generation3d/'
G3S=G3+'🏅️standards/🔖️1/🪆️subsets/✳️any/'
F=P+'🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/'
PB=P+'📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/'
MOD=P+'📖️playbook/🧩️extensions/🌀️procedural/🦀️.rs'
APPS={
 'g2e':([(G2+'✏️editor/🦀️.rs','create_generation2d_app')],False),
 'g2v':([(G2+'👁️viewer/🦀️.rs','create_generation2d_viewer')],True),
 'g3e':([(G3+'🦀️.rs','create_generation3d_app_part_%d'%i) for i in range(1,6)],False),
 'g3v':([(G3S+'👁️viewer/📜️viewer-manifest/🦀️.rs','create_generation3d_viewer')],True),
 'flow':([(F+'✏️editor/🚀️app-assembly/🦀️.rs','create_flow_app')],False),
 'pb':([(PB+'✏️editor/🦀️.rs','create_playbook_play_app')],False),
 'module':([(MOD,'create_module_app')],False),
}
ENUMS={'g2e':(G2+'✏️editor/🎮️dispatch/🦀️.rs','Generation2dCommand'),'g2v':(G2+'👁️viewer/🌐️flow-eval/🦀️.rs','Generation2dViewCommand'),
 'g3e':(G3S+'✏️editor/🎮️dispatch/🦀️.rs','Generation3dCommand'),'g3v':(G3S+'👁️viewer/🪪️view-constants-and-instance-operation-owner/🦀️.rs','Generation3dViewCommand'),
 'flow':(F+'✏️editor/🕹️flow-command/🦀️.rs','FlowCommand'),'pb':(PB+'✏️editor/🦀️.rs','PlaybookCommand')}
def toolids(k):
    path,n=ENUMS[k];s=open(S+'/'+path).read();i=s.index('enum '+n+' for');j=s.index('\n    }',i)
    return re.findall(r'"([^"]+)"\s+as\s+"',s[i:j])
if __name__=='__main__':
    for k,(parts,v) in APPS.items():
        a,c,mig=analyze(k,parts,v)
        print('==',k,len(a),'actions',len(c),'commands')
        if k in ENUMS:
            t=toolids(k)
            print(k,'TOOL ids',len(t),'declared-not-in-enum',sorted((set(a)|set(c))-set(t)),'enum-not-declared',sorted(set(t)-set(a)-set(c)),'expected proofs',len(set(t)&mig))
