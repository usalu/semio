"""✂️ Writes the edits of lean-actor-input-stage and lean-txt-tests-stage into their staged trees. Run once from the checkout root."""
import os,re,json
S=os.path.expanduser('~/.local/share/semio/')
def rd(p):
    with open(p,encoding='utf-8') as h: return h.read()
def wr(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    with open(p,'w',encoding='utf-8',newline='') as h: h.write(s)
def sub(s,old,new,count=1):
    assert s.count(old)==count,(old,s.count(old))
    return s.replace(old,new)
def lockdeps(s,name,add=(),remove=()):
    blocks=s.split('[[package]]')
    hit=[i for i,b in enumerate(blocks) if b.startswith('\nname = "%s"\n'%name)]
    assert len(hit)==1,name
    b=blocks[hit[0]]
    m=re.search(r'dependencies = \[\n(.*?)\]',b,re.S)
    deps=re.findall(r'"([^"]+)"',m.group(1))
    for r in remove: deps.remove(r)
    deps=sorted(set(deps)|set(add))
    blocks[hit[0]]=b[:m.start(1)]+''.join(' "%s",\n'%d for d in deps)+b[m.end(1):]
    return '[[package]]'.join(blocks)

A=S+'lean-actor-input-stage/tree/'
W='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/'
p=A+W+'🦀️.rs'; s=rd(p)
s=sub(s,'use semio_plugin_actor_input_decoder::advance as advance_json;','use semio_plugin_actor_input_decoder::{self as decode,advance as advance_json};')
s=sub(s,'{command_page_poll,decode,empty_poll,','{command_page_poll,empty_poll,')
wr(p,s)
p=A+W+'🛬️decoder/🦀️.rs'; s=rd(p)
s=sub(s,'//! 🛬️ Concrete JSON receive and take steps for an actor\'s original typed input.','//! 🛬️ Concrete JSON receive, take and close steps for an actor\'s original typed input: the only unit that instantiates the typed receiver.')
s=sub(s,'use semio_framework_job::{OriginalTurnFailure, StepContext};\nuse semio_framework_pack_json_output_receiving::{OriginalJsonOutputOutcome, OriginalJsonOutputSource};\n',
'''use semio_framework_actor::OriginalJobSource;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_job_native_decode::OriginalNativeDecodeOutcome;
use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose, OriginalJsonOutputOutcome, OriginalJsonOutputSource};
use semio_framework_value::{RetainedCloneStep, retirement::controlled::ControlledRetirement};
''')
old=rd(W+'📡️wire/🛬️decode.rs')
s=s.rstrip('\n')+'\n\n'+old[old.index('pub fn close('):]
wr(p,s)
p=A+W+'📡️wire/🦀️.rs'; s=rd(p)
s=sub(s,'\n\n#[path="🛬️decode.rs"]\npub mod decode;','')
wr(p,s)
M='../../../../../../../../../../../🔨️modules/'
p=A+W+'📡️wire/📦️packages/🦀️rust/Cargo.toml'; s=rd(p)
for n in ('semio-framework-actor','semio-framework-pack-json-output-receiving'):
    s,c=re.subn(r'^%s = .*\n'%n,'',s,flags=re.M); assert c==1,n
wr(p,s)
p=A+W+'🛬️decoder/📦️packages/🦀️rust/Cargo.toml'; s=rd(p)
s=sub(s,'[dependencies]\n','[dependencies]\nsemio-framework-actor = { path = "%s🎭️actor/📦️packages/🦀️rust" }\n'%M)
s=sub(s,'semio-framework-pack-json-output-receiving = ','semio-framework-job-native-decode = { path = "%s🧵️job/⏱️context/🛬️decode/📦️packages/🦀️rust" }\nsemio-framework-pack-json-output-receiving = '%M)
s=sub(s,'semio-plugin-abi = ','semio-framework-value = { path = "%s🌱️value/📦️packages/🦀️rust" }\nsemio-plugin-abi = '%M)
wr(p,s)
for l in ('Cargo.lock','✏️s/Cargo.lock','🌎️hub/Cargo.lock','🧰️framework/Cargo.lock'):
    s=rd(A+l)
    s=lockdeps(s,'semio-plugin-actor-input-wire',remove=('semio-framework-actor','semio-framework-pack-json-output-receiving'))
    s=lockdeps(s,'semio-plugin-actor-input-decoder',add=('semio-framework-actor','semio-framework-job-native-decode','semio-framework-value'))
    wr(A+l,s)

X=S+'lean-txt-tests-stage/tree/'
T='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/'
OU='🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust'
NU='🧩️assembly/📦️packages/🦀️rust'
OLD,NEW='semio-s-artifact-stdio-txt-tests','semio-s-artifact-stdio-txt-assembly'
def rebase(path): return os.path.relpath(os.path.normpath(os.path.join(T+OU,path)),T+NU)
s=rd(T+OU+'/Cargo.toml')
s=re.sub(r'path = "(\.\./[^"]+)"',lambda m:'path = "%s"'%rebase(m.group(1)),s)
s=sub(s,'name = "%s"'%OLD,'name = "%s"'%NEW)
s=sub(s,'Component crate of semio-s-artifact-stdio-txt: tests','Component crate of semio-s-artifact-stdio-txt: standard and subset declaration, io registry and app roster')
w=re.search(r'^workspace = "([^"]+)"',s,re.M).group(1)
s=sub(s,'workspace = "%s"'%w,'workspace = "../../.."')
wr(X+T+NU+'/Cargo.toml',s)
s=rd(T+OU+'/🦀️.rs')
s=sub(s,'//! 🔬️ tests of `semio-s-artifact-stdio-txt` — a path-preserving carve of the artifact root mounts.','//! 🧩️ Assembly of `semio-s-artifact-stdio-txt`: standard and subset declaration, io registry, app roster — a path-preserving carve of the artifact root mounts.')
wr(X+T+NU+'/🦀️.rs',s)
def mount(m):
    path=m.group(1)
    if path=='.' : return m.group(0)
    return '#[path = "%s"]'%os.path.relpath(os.path.normpath(os.path.join(T+OU,'🪞️mirror',path)),T+NU+'/🪞️mirror')
s=re.sub(r'#\[path = "([^"]+)"\]',mount,rd(T+OU+'/🪞️mirror/🦀️.rs'))
for path in re.findall(r'#\[path = "([^"]+)"\]',s):
    if path!='.': assert os.path.isfile(os.path.normpath(os.path.join(T+NU,'🪞️mirror',path))),path
wr(X+T+NU+'/🪞️mirror/🦀️.rs',s)

p=X+T+'🦀️.rs'; s=rd(p); s=s.replace('semio_s_artifact_stdio_txt_tests','semio_s_artifact_stdio_txt_assembly'); wr(p,s)
p=X+T+'Cargo.toml'; s=sub(rd(p),'    "%s",\n'%OU,''); wr(p,sub(s,'    "📦️packages/🦀️rust",\n','    "📦️packages/🦀️rust",\n    "%s",\n'%NU))
p=X+T+'📦️packages/🦀️rust/Cargo.toml'; s=rd(p)
s=sub(s,'%s = { path = "../../%s" }'%(OLD,OU),'%s = { path = "../../%s" }'%(NEW,NU)); wr(p,s)
p=X+T+'📦️packages/🦀️rust/📜️script.ts'; wr(p,sub(rd(p),'"%s"'%OLD,'"%s"'%NEW))

def renamelock(s):
    parts=s.split('[[package]]')
    head,blocks=parts[0],parts[1:]
    blocks=[b.replace('"%s"'%OLD,'"%s"'%NEW) for b in blocks]
    moved=[b for b in blocks if b.startswith('\nname = "%s"\n'%NEW)]
    assert len(moved)==1
    last=blocks[-1]
    trail=last[len(last.rstrip('\n')):]
    blocks=[b.rstrip('\n') for b in blocks]
    name=lambda b:re.match(r'\nname = "([^"]+)"',b).group(1)
    b=moved[0].rstrip('\n'); blocks.remove(b)
    at=next((i for i,o in enumerate(blocks) if name(o)>NEW),len(blocks)); blocks.insert(at,b)
    out=head+''.join('[[package]]'+b+'\n\n' for b in blocks[:-1])+'[[package]]'+blocks[-1]+trail
    def order(m):
        d=sorted(m.group(1).splitlines(),key=lambda l:l.strip().strip('",'))
        return 'dependencies = [\n'+''.join(l+'\n' for l in d)+']' if NEW in m.group(1) else m.group(0)
    return re.sub(r'dependencies = \[\n(.*?)\]',order,out,flags=re.S)
for l in (T+'Cargo.lock','✏️s/Cargo.lock','🌎️hub/Cargo.lock'):
    wr(X+l,renamelock(rd(X+l)))

p=X+'🔒️dependencies.json'; lines=rd(p).split('\n')
old,new=['"%s%s/Cargo.toml"'%(T,u) for u in (OU,NU)]
root='"%s📦️packages/🦀️rust/Cargo.toml"'%T
for i in reversed([i for i,l in enumerate(lines) if l.strip().strip(',')==old]):
    del lines[i]
    at=next(n for n in range(i,len(lines)) if lines[n].strip().strip(',')==root)
    comma=',' if lines[at].endswith(',') else ''
    lines[at:at+1]=[lines[at].rstrip(',')+',',lines[at].rstrip(',').replace(root,new)+comma]
s='\n'.join(lines); json.loads(s); wr(p,s)

p=X+'📋️build-owners.json'; s=rd(p)
m=re.search(r'( *)\{\n *"name": "%s",\n *"root": "[^"]+",\n *"manifest": "[^"]+",\n *"packages": \[\]\n *\},\n'%OLD,s)
entry=m.group(0).replace(OLD,NEW).replace(T+OU,T+NU)
s=s[:m.start()]+s[m.end():]
at=next(n.start() for n in re.finditer(r' *\{\n *"name": "(semio-s-artifact-stdio-txt[^"]*)",',s) if n.group(1)>NEW)
s=s[:at]+entry+s[at:]; json.loads(s); wr(p,s)
