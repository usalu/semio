"""🧬️ PROPOSAL beside stage-reach.py, not in place: one line per stage, `moves the graph version: yes|no, by <file>`. It only warns: it prints, it never changes stage-reach's exit code.
The version is read where the graph reads it: the inference protocol of `🔖️stamps/🧬️schema` (the authored stamp of every inferrer, its fragments) and, for the derived inferrers, the conformance corpus of `🔖️stamps/🧮️conformance` (schemas and import lists of the providers, with the graph's own import expression). No list is copied here.
`no` means: no text change that moves a stamp. Behaviour that only the corpus outputs show, and loaded code that no fragment claims (it counts by its bytes), cannot be told from paths; the line says so where the stage touches a corpus.
To adopt: copy `moves` and `line` into stage-reach.py and print `line(p,H+n)` after its sync digest line.
Usage, from the checkout root: python3 -I stage-reach-graph-version-proposal.py <stage>… | --test"""
import json,os,re,sys
H=os.path.expanduser('~/.local/share/semio/')
LIB='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/'
AT=LIB+'🏗️build/🕸️graph/📥️inference/🔖️stamps/'
STAMPS,CORPUS,CORPUS_SCHEMA=AT+'🧬️schema/🔣️.json',AT+'🧮️conformance/🔣️.json',AT+'🧮️conformance/🧬️schema/🔣️.json'
def moves(paths,live,staged):
    """live(path) and staged(path) answer a file's text, None when there is none. Returns (file that moves a version or None, corpus file touched or None)."""
    of=lambda p:staged(p) if p in paths else live(p)
    protocol=lambda t:json.loads(t)['definitions']['Protocol']['const']
    before,after=protocol(live(STAMPS)),protocol(of(STAMPS))
    if before!=after:return STAMPS,None
    spec=re.compile(json.loads(of(CORPUS_SCHEMA))['definitions']['SourceProbe']['const']['expression'])
    imports=lambda t:None if t is None else sorted({next(g for g in m.groups() if g) for m in spec.finditer(t)})
    canon=lambda t:None if t is None else json.dumps(json.loads(t),sort_keys=True,ensure_ascii=False)
    was,now=(json.loads(t)['providers'] for t in (live(CORPUS),of(CORPUS)))
    corpus=None
    for name in after['derived']:
        if was.get(name)!=now.get(name):return CORPUS,None
        row=now[name]
        for key,read in (('schemas',canon),('entries',imports)):
            for x in row[key]:
                if LIB+x in paths and read(live(LIB+x))!=read(staged(LIB+x)):return LIB+x,None
        for x in sorted(paths):
            if x in [LIB+f for f in row['fixtures'].values()] or any(s in x for s in after['inferrers'][name]['sources']):corpus=x
    return None,corpus
def reader(root):
    def read(p):
        try:return open(os.path.join(root,p),encoding='utf8').read()
        except FileNotFoundError:return None
    return read
def line(paths,stage):
    by,corpus=moves(set(paths),reader('.'),reader(stage+'/tree'))
    if by:return 'moves the graph version: yes, by '+by[-95:]
    return 'moves the graph version: no (cannot see a change whose author did not raise the number)'+(' (corpus touched, its outputs decide: %s)'%corpus[-70:] if corpus else '')
def test():
    protocol=lambda stamp:json.dumps({'definitions':{'Protocol':{'const':{'derived':['d'],'inferrers':{'d':{'stamp':stamp,'sources':['d-dir/']}}}}}})
    base={STAMPS:protocol('x/1'),CORPUS:json.dumps({'providers':{'d':{'entries':['d-dir/e.ts'],'schemas':['d-dir/s.json'],'fixtures':{'m':'f.json'}}}}),
          CORPUS_SCHEMA:json.dumps({'definitions':{'SourceProbe':{'const':{'expression':'from\\s*"([^"]+)"'}}}}),LIB+'d-dir/e.ts':'import a from "./a"\n1',LIB+'d-dir/s.json':'{"a":1,"b":2}',LIB+'f.json':'[]',LIB+'other.ts':'1'}
    for name,change,by,touched in [
        ('a bumped stamp',{STAMPS:protocol('x/2')},STAMPS,None),
        ('a reformatted schema',{LIB+'d-dir/s.json':'{ "b": 2, "a": 1 }'},None,LIB+'d-dir/s.json'),
        ('a changed schema',{LIB+'d-dir/s.json':'{"a":2}'},LIB+'d-dir/s.json',None),
        ('a new import of an entry',{LIB+'d-dir/e.ts':'import a from "./a"\nimport b from "./b"\n1'},LIB+'d-dir/e.ts',None),
        ('the body of an entry',{LIB+'d-dir/e.ts':'import a from "./a"\n2'},None,LIB+'d-dir/e.ts'),
        ('a fixture of the corpus',{LIB+'f.json':'[1]'},None,LIB+'f.json'),
        ('a file of no inferrer',{LIB+'other.ts':'2'},None,None)]:
        got=moves(set(change),base.get,{**base,**change}.get);assert got==(by,touched),(name,got)
    real=json.loads(reader('.')(STAMPS))['definitions']['Protocol']['const']['inferrers']
    assert re.fullmatch(r'semio\.graph-inferrer\.project-nodes/\d+',real['project-nodes']['stamp'])
    assert moves(set(),reader('.'),reader('.'))==(None,None);print('passes')
if __name__=='__main__':
    if '--test' in sys.argv:test();sys.exit()
    for n in sys.argv[1:]:
        j=json.load(open(H+n+'/stage.json',encoding='utf8'));t=H+n+'/tree/'
        p=set(j['bases'])|set(j.get('deletes') or [])
        print(n,'|',line(p,H+n))
