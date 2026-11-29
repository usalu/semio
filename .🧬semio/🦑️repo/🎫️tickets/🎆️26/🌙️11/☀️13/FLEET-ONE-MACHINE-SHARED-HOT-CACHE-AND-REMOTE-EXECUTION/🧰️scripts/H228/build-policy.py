"""H228: rewrites the test-file policy from the row table of H212 to rules: usage build-policy.py <old-policy> <new-policy> <tests.tsv> <owners.json> <oracle.py>.
The rules, sources and the exceptions (the unowned Vitest files whose evidence of H191 deviates from the rule) are generated once; no script keeps them in step afterwards."""
import importlib.util,json,posixpath,re,sys,types
sys.modules.setdefault("tomllib",types.ModuleType("tomllib"))
old_path,new_path,tests,owners_path,oracle=sys.argv[1:6]
old=json.load(open(old_path,encoding="utf8"))
spec=importlib.util.spec_from_file_location("oracle",oracle);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
JS=[".ts",".tsx",".mts",".js",".mjs"];TICKETS=".🧬semio/🦑️repo/🎫️tickets"
rules=[
 {"id":"suite-table","runner":"bun-test","environment":"node","extensions":JS,"imports":["bun-test","none"],"owners":["table"]},
 {"id":"bun-test","runner":"bun-test","environment":"node","extensions":JS,"imports":["bun-test"],"owners":["config","nobody"],"outside":[TICKETS]},
 {"id":"vitest-config","runner":"vitest","environment":"config","extensions":JS,"imports":["vitest"],"owners":["config"],"outside":[TICKETS]},
 {"id":"vitest-unowned-browser","runner":"vitest","environment":"browser","extensions":JS,"imports":["vitest"],"owners":["nobody"],"sources":["browser"],"outside":[TICKETS]},
 {"id":"vitest-unowned-dom","runner":"vitest","environment":"dom","extensions":JS,"imports":["vitest"],"owners":["nobody"],"sources":["dom"],"outside":[TICKETS]},
 {"id":"vitest-unowned-node","runner":"vitest","environment":"node","extensions":JS,"imports":["vitest"],"owners":["nobody"],"sources":["plain"],"outside":[TICKETS]},
 {"id":"tickets","runner":"bun-test","environment":"node","extensions":JS,"under":[TICKETS]},
 {"id":"cargo-test","runner":"cargo-test","environment":"native","extensions":[".rs"]},
 {"id":"go-test","runner":"go-test","environment":"native","extensions":[".go"]},
]
G1="HTML[A-Za-z]*Element|SVG[A-Za-z]*Element|localStorage|sessionStorage|getComputedStyle|DOMParser|MutationObserver|ResizeObserver|IntersectionObserver|matchMedia|requestAnimationFrame|cancelAnimationFrame|MouseEvent|KeyboardEvent|PointerEvent|DocumentFragment"
G2="document\\.(?:createElement|createElementNS|createTextNode|createEvent|querySelector|querySelectorAll|getElementById|getElementsBy\\w+|body|head|documentElement|activeElement|addEventListener|removeEventListener|title|cookie|hidden)|window\\.(?:addEventListener|removeEventListener|innerWidth|innerHeight|devicePixelRatio|location|navigator|dispatchEvent|scrollTo|open|history)|navigator\\.|globalThis\\.(?:window|document)"
sources={
 "browser":["@vitest-environment\\s+browser","from\\s*[\"'](?:@vitest/browser[a-z/-]*|playwright[a-z/-]*)[\"']"],
 "dom":["@vitest-environment\\s+(?:jsdom|happy-dom)","from\\s*[\"'](?:@testing-library/[a-z-]+|jsdom|happy-dom|react-dom(?:/[a-z-]+)?)[\"']","GlobalRegistrator"],
 "globals":"(?<![\\w$.])(?:"+G1+")\\b|(?<![\\w$.])(?:"+G2+")",
 "guard":"typeof\\s+(?:document|window|navigator|Element|localStorage|sessionStorage|HTML[A-Za-z]*Element|SVG[A-Za-z]*Element|DOMParser|MutationObserver|ResizeObserver|IntersectionObserver|matchMedia|requestAnimationFrame|cancelAnimationFrame|getComputedStyle)\\b",
}
owners=json.load(open(owners_path,encoding="utf8"))["owners"];envs=json.load(open(owners_path,encoding="utf8"))["envs"]
def config_env(o):
    e=json.loads(envs[o["root"]+"|"+o["config"]]);return "browser" if e["browser"] else "dom" if e["environment"] in("jsdom","happy-dom") else "node"
def old_env(file):
    best=None
    for row in old["declarations"]:
        if row["runner"]!="vitest":continue
        for path in row["paths"]:
            if file==path or file.startswith(path+"/"):
                if best is None or len(path)>best[0]:best=(len(path),row["environment"])
    return best and best[1]
ruleset={"runners":old["runners"],"rules":rules,"sources":sources,"exceptions":[]}
exceptions=[]
for line in open(tests,encoding="utf8"):
    file,imp=line.rstrip("\n").split("\t")
    if imp!="vitest" or file in owners:continue
    text=open("/Users/ueli/Documents/semio/"+file,encoding="utf8",errors="replace").read()
    facts=module.facts_of(ruleset,text,"nobody",None)
    got=module.declared(ruleset,file,facts);want=old_env(file)
    if got is None or want is None:print("unresolved",file,facts);continue
    if got["environment"]!=want:exceptions.append({"file":file,"environment":want})
exceptions.sort(key=lambda r:r["file"])
print(len(exceptions),"exceptions")
text=open(new_path,encoding="utf8").read()
ns='"import\\\\s*\\\\*\\\\s*as\\\\s+\\\\w+\\\\s*from\\\\s*[\\"\']bun:test[\\"\']"'
anchor='[\\"\'][^\\"\']*/🧪️test/🟦️\\\\.ts[\\"\']"'
assert text.count(anchor)==1
text=text.replace(anchor,anchor+", "+ns)
a=text.index('  "declarations": [');b=text.index('  "discovery":')
def line(v,pad):return pad+json.dumps(v,ensure_ascii=False)
block='  "rules": [\n'+",\n".join(line(r,"    ") for r in rules)+'\n  ],\n  "exceptions": [\n'+",\n".join(line(r,"    ") for r in exceptions)+'\n  ],\n  "sources": {\n'+",\n".join("    "+json.dumps(k)+": "+json.dumps(v,ensure_ascii=False) for k,v in sources.items())+'\n  },\n'
text=text[:a]+block+text[b:]
n=text.count('      "runner": "bun-test",\n      "environment": "node"\n    }')
text=re.sub(r',\n      "runner": "bun-test",\n      "environment": "node"\n    \}',"\n    }",text)
print("tables fixed",n)
open(new_path,"w",encoding="utf8").write(text)
json.loads(text)
