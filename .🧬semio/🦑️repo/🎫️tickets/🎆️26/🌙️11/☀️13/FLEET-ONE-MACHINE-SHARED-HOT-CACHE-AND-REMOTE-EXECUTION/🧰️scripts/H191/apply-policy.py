import json,sys,re,collections
S1=sys.argv[1];GEN=sys.argv[2];OUT=sys.argv[3]
t=open(S1).read()
gen=json.load(open(GEN))
def rep(a,b,n=1):
    global t
    assert t.count(a)==n,(a[:70],t.count(a))
    t=t.replace(a,b)
home='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json'
BUN=[r'''\{[^}]*\b(test|it|describe)\b[^}]*\}\s*from\s*["']bun:test["']''',r'''\{[^}]*\b(test|it|describe)\b[^}]*\}\s*from\s*["'][^"']*/🧪️test/🟦️\.ts["']''']
VIT=[r'''\{[^}]*\b(test|it|describe)\b[^}]*\}\s*from\s*["']vitest["']''']
J=lambda x:json.dumps(x,ensure_ascii=False)
TS=[".ts",".tsx",".mts",".js",".mjs"]
runners=[
 {"id":"bun-test","extensions":TS,"environments":["node"],"imports":BUN,"markers":["bun:test","🧪️test/🟦️.ts"]},
 {"id":"vitest","extensions":TS,"environments":["node","dom","browser"],"imports":VIT,"markers":["vitest"]},
 {"id":"cargo-test","extensions":[".rs"],"environments":["native"],"imports":[],"needs":{"managed":["rust"]}},
 {"id":"go-test","extensions":[".go"],"environments":["native"],"imports":[],"needs":{"managed":["go"]}},
 {"id":"python","extensions":[".py"],"environments":["native"],"imports":[]},
]
SLUG={'🧰️framework':'framework','✏️s':'plugins','🌎️hub':'hub','🎓️teaching':'teaching','♻️mit-bestand':'legacy','.storybook':'storybook','🧪️tests':'checkout-tests','🏢️semio-tech':'company','👴️leutwiler':'archive'}
rows=collections.OrderedDict()
for r in gen['rows']:
    by=collections.defaultdict(list)
    for p in r['paths']:by[p.split('/')[0]].append(p)
    for top,ps in sorted(by.items()):
        slug=SLUG.get(top)
        assert slug,top
        rid='%s-%s-%s'%(r['runner'],r['environment'],slug)
        rows[rid]={"id":rid,"runner":r['runner'],"environment":r['environment'],"paths":sorted(ps)}
decl=list(rows.values())
roots=sorted({p.split('/')[0] for d in decl for p in d['paths']})
skip=["node_modules","target","dist",".cache","🗑️generated","bazel-out",".nx",".git","generated"]
def block(name,items,fmt):
    return '  "%s": [\n%s\n  ],\n'%(name,',\n'.join(fmt(i) for i in items))
runner_txt=block('runners',runners,lambda r:'    '+J(r))
def drow(d):
    paths=',\n'.join('      '+J(p) for p in d['paths'])
    return '    {\n      "id": %s,\n      "runner": %s,\n      "environment": %s,\n      "paths": [\n%s\n      ]\n    }'%(J(d['id']),J(d['runner']),J(d['environment']),paths)
decl_txt=block('declarations',decl,drow)
extra='  "home": %s,\n'%J(home)+runner_txt+decl_txt+'  "discovery": {"roots": %s, "skip": %s},\n'%(J(roots),J(skip))+'  "native": {"budgetMs": 900000, "go": {"manifest": "go.mod"}, "cargo": {"manifest": "Cargo.toml", "manifestLocations": [".", "📦️packages/🦀️rust"], "arguments": ["cargo", "--store=shared", "--configuration=prototype", "--"]}},\n'
rep('  "tables": [\n',extra+'  "tables": [\n')
rep('      "launchers": true\n    },','      "launchers": true,\n      "runner": "bun-test",\n      "environment": "node"\n    },',2)
rep('      "launchers": false\n    }','      "launchers": false,\n      "runner": "bun-test",\n      "environment": "node"\n    }')
rep('    "route": "test-file-oracle",','    "route": "test-file-oracle",\n    "runner": "python",')
j=json.loads(t)
open(OUT,'w').write(t)
print(len(decl),'rows',sum(len(d['paths']) for d in decl),'paths',roots)
