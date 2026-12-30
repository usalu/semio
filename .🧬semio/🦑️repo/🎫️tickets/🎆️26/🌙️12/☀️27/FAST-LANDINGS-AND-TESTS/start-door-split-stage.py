"""✂️ Builds `start-door-test-in-seven-stage` (tests only), on top of `publishing-holds-a-broken-file-stage`: the main test of the start code becomes seven files by subject beside its neighbours, its common helpers one fixture module, every case exactly once with its text unchanged, the vectors where they were. It checks that no line got lost. Usage: python3 -I start-door-split-stage.py"""
import collections,hashlib,json,os,re,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='start-door-test-in-seven-stage';S=H+ID+'/';UNDER=H+'publishing-holds-a-broken-file-stage/tree/'
F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/';OLD=F+'🚦️trampoline/🟦️.ts';HELPER=F+'🧫️fixtures/🚦️start-door.ts'
CEILINGS='🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🧪️tests/⏳️literal-deadlines/🔣️.json'
SUBJECTS=[('🚪️sealed-door','🚪️ The sealed door as a command meets it: what it runs, its exit code and signals, long operands, a snapshot that no longer loads and the entry itself.',[1,2,3,4,5,6,13]),
 ('🧷️explicit-promotion','🧷️ Explicit promotion: when a command keeps the snapshot it found and when it promotes first.',[7,8,9,10,11]),
 ('🚦️trampoline','🚦️ The door and its kernels as one group: what is asked of each, what runs in the background and what a promote run moves. It keeps the old name and folder, beside the vectors its cases read.',[12,14,15,16,23]),
 ('⏳️busy-install','⏳️ An install that meets a promotion in flight: it retries for a green adoption, can be cancelled, and refuses otherwise.',[17,18,19,20,21]),
 ('📌️command-pins','📌️ What a command pins for the commands it runs.',[22,24,27]),
 ('🛟️recovery','🛟️ When the live tree cannot be promoted: recovery commands, an old store, adoption and the previous lane.',[25,26,29,33]),
 ('🌱️readiness-stage','🌱️ A current command that is cancelled, and the commands of a readiness or bootstrap stage.',[28,30,31,32])]
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
def keep(path):
    source=(UNDER if os.path.exists(UNDER+path) else R)+path;raw=open(source,'rb').read();digest=hashlib.sha256(raw).hexdigest();bases[path]=digest;open(S+'base/'+digest,'wb').write(raw);return raw.decode()
def put(path,text):
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
text=keep(OLD);starts=[m.start() for m in re.finditer(r'^test[\.(]',text,re.M)];head=text[:starts[0]];cases=[];between=''
for a,b in zip(starts,starts[1:]+[len(text)]):
    block=text[a:b];end=re.search(r'^\}.*\);?[ \t]*$',block,re.M).end();cases.append(block[:end]+'\n');between+=block[end:].strip('\n')+'\n' if block[end:].strip() else ''
assert len(cases)==33 and sorted(n for _,_,numbers in SUBJECTS for n in numbers)==list(range(1,34))
region=head+between;imports=re.findall(r'^import\s*.*?from\s*"[^"]+"(?:\s*with\s*\{[^}]*\})?;?[ \t]*$',region,re.M)
body=region
for line in imports:body=body.replace(line+'\n','',1)
docstring=re.search(r'^/\*\*.*?\*/\n',body,re.S|re.M).group(0);body=body.replace(docstring,'',1).strip('\n')
def parsed(line):
    match=re.match(r'import\s*(.*?)\s*from\s*"([^"]+)"(.*?);?\s*$',line);clause,source,tail=match.groups();default=None;named=[]
    brace=re.search(r'\{(.*)\}',clause)
    if brace:named=[part.strip() for part in brace.group(1).split(',') if part.strip()];clause=clause[:brace.start()]
    default=clause.strip().rstrip(',').strip() or None
    return default,named,source,tail
def bound(part):return part.split(' as ')[-1].replace('type ','').strip()
def used(name,code):return re.search(r'(?<![\w$.])'+re.escape(name)+r'(?![\w$])',code) is not None
def needed(code,move):
    out=[]
    for line in imports:
        default,named,source,tail=parsed(line);chosen=[part for part in named if used(bound(part),code)];first=default if default and used(default,code) else None
        if not first and not chosen:continue
        clause=','.join(([first] if first else [])+(['{'+','.join(chosen)+'}'] if chosen else []))
        out.append(f'import {clause} from "{move(source)}"{tail};')
    return out
helper_names=re.findall(r'^const (\w+)\s*=',body,re.M)+['removeRootsV1'];helpers=re.sub(r'^const ',"export const ",body,flags=re.M)
old_cleanup=re.search(r'^afterAll\(.*$',helpers,re.M).group(0)
assert old_cleanup=='afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});'
helpers=helpers.replace(old_cleanup,'export const removeRootsV1=()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});};')
assert not os.path.exists(R+HELPER);bases[HELPER]=None
put(HELPER,docstring+'\n'.join(needed(helpers,lambda source:source))+'\n\n'+helpers+'\n')
ceiling=json.loads(keep(CEILINGS));relative=lambda path:path[len('🧰️framework/'):]
left=ceiling['ceilings'].pop(relative(OLD));forms=[re.compile(form['pattern'],re.M) for form in ceiling['forms']];held={}
written={}
for folder,summary,numbers in SUBJECTS:
    path=F+folder+'/🟦️.ts';assert folder=='🚦️trampoline' or not os.path.exists(R+path),path
    code=''.join(cases[n-1] for n in numbers);move=lambda source:'../🚦️trampoline/'+source[2:] if folder!='🚦️trampoline' and source.startswith('./') and source.endswith('.json') else source
    names=[name for name in helper_names if name=='removeRootsV1' or used(name,code)]
    lines=needed(code,move);test_line=next(line for line in lines if '"bun:test"' in line);lines[lines.index(test_line)]=test_line.replace('{','{afterAll,',1) if 'afterAll' not in test_line else test_line
    written[path]=f'/** {summary}\n * @see ../🧫️fixtures/🚦️start-door.ts the common helpers, ../../🚦️trampoline/🟦️.ts */\n'+'\n'.join(lines)+'\nimport {'+','.join(names)+'} from "../🧫️fixtures/🚦️start-door.ts";\n\nafterAll(removeRootsV1);\n\n'+'\n'.join(cases[n-1] for n in numbers)
    bases.setdefault(path,None);put(path,written[path])
    count=sum(1 for form in forms for match in form.finditer(written[path]) if int(match[1].replace('_',''))>=ceiling['thresholdMilliseconds'])
    if count:held[relative(path)]=count
for path,count in held.items():
    share=min(count,left);left-=share
    if share:ceiling['ceilings'][path]=share
put(CEILINGS,json.dumps(ceiling,ensure_ascii=False,indent=2)+'\n')
lost=collections.Counter(line.strip().removeprefix('export ') for line in text.split('\n') if line.strip() and not line.startswith('import'))
found=collections.Counter(line.strip().removeprefix('export ') for output in [open(S+'tree/'+HELPER,encoding='utf8').read(),*written.values()] for line in output.split('\n') if line.strip())
missing={line:n-found[line] for line,n in lost.items() if found[line]<n}
missing.pop(old_cleanup,None)
assert not missing,list(missing)[:5]
for number,case in enumerate(cases,1):assert sum(output.count(case) for output in written.values())==1,number
json.dump({"version":1,"id":ID,"lane":"agent","title":"The main test of the start code in seven files by subject","after":["publishing-holds-a-broken-file-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print('cases per file',[len(numbers) for _,_,numbers in SUBJECTS],'| literal deadlines per file',list(held.values()),'| old ceiling left unplaced',left)
