"""H228: rewrites the fixture corpus of the runner law from the row table to rules: usage make-corpus.py <corpus.json> <policy.json>."""
import json,sys
path,policy=sys.argv[1:3]
d=json.load(open(path,encoding="utf8"));pol=json.load(open(policy,encoding="utf8"))
bun=next(r for r in pol["runners"] if r["id"]=="bun-test")
d["rules"]["runners"][0]["imports"]=bun["imports"];d["rules"]["runners"][0]["markers"]=bun["markers"]
d["rules"]["runners"][1]["markers"]=["vitest"]
JS=[".ts",".tsx"]
del d["rules"]["declarations"]
d["rules"]["rules"]=[
 {"id":"suite-table","runner":"bun-test","environment":"node","extensions":JS,"imports":["bun-test","none"],"owners":["table"]},
 {"id":"bun-test","runner":"bun-test","environment":"node","extensions":JS,"imports":["bun-test"],"owners":["config","nobody"],"outside":["tickets"]},
 {"id":"vitest-config","runner":"vitest","environment":"config","extensions":JS,"imports":["vitest"],"owners":["config"],"outside":["tickets"]},
 {"id":"vitest-unowned-browser","runner":"vitest","environment":"browser","extensions":JS,"imports":["vitest"],"owners":["nobody"],"sources":["browser"],"outside":["tickets"],"needs":{"system":["chromium"]}},
 {"id":"vitest-unowned-dom","runner":"vitest","environment":"dom","extensions":JS,"imports":["vitest"],"owners":["nobody"],"sources":["dom"],"outside":["tickets"]},
 {"id":"vitest-unowned-node","runner":"vitest","environment":"node","extensions":JS,"imports":["vitest"],"owners":["nobody"],"sources":["plain"],"outside":["tickets"]},
 {"id":"tickets","runner":"bun-test","environment":"node","extensions":JS,"under":["tickets"]},
 {"id":"cargo-test","runner":"cargo-test","environment":"native","extensions":[".rs"],"needs":{"managed":["cargo-nextest"],"conditions":["case-sensitive-file-system"]}},
 {"id":"go-test","runner":"go-test","environment":"native","extensions":[".go"]},
]
d["rules"]["exceptions"]=[{"file":"pkg/odd.ts","environment":"node"},{"file":"pkg/needs-dom.ts","environment":"dom"}]
d["rules"]["sources"]=pol["sources"]
def f(imported="none",owner="nobody",source="plain",config=None):
    r={"imported":imported,"owner":owner,"source":source}
    if config:r["config"]=config
    return r
cases=[
 ("table-bun-no-import","pkg/a.ts",f(owner="table")),
 ("table-bun-import","pkg/a.ts",f("bun-test","table")),
 ("table-vitest-refused","pkg/a.ts",f("vitest","table")),
 ("bun-unowned","pkg/a.ts",f("bun-test")),
 ("bun-beats-config","pkg/a.tsx",f("bun-test","config",config="dom")),
 ("vitest-config-dom","pkg/a.ts",f("vitest","config",config="dom")),
 ("vitest-config-node","pkg/a.ts",f("vitest","config",config="node")),
 ("vitest-unowned-plain","pkg/a.ts",f("vitest")),
 ("vitest-unowned-dom","pkg/a.ts",f("vitest",source="dom")),
 ("vitest-unowned-browser","pkg/a.ts",f("vitest",source="browser")),
 ("both-imports","pkg/a.ts",f("both")),
 ("no-import-no-owner","pkg/a.ts",f()),
 ("ticket-any-import","tickets/x/a.ts",f()),
 ("ticket-vitest-import","tickets/x/a.ts",f("vitest",source="dom")),
 ("sibling-prefix-is-not-tickets","tickets-x/a.ts",f()),
 ("exception-node","pkg/odd.ts",f("vitest",source="dom")),
 ("exception-dom","pkg/needs-dom.ts",f("vitest")),
 ("rust-needs-union","crates/a/tests/t.rs",f()),
 ("go","tools/x/x_test.go",f()),
 ("extension-filters","pkg/a.mts",f("bun-test")),
 ("python-has-no-rule","pkg/a.py",f()),
]
d["resolution"]=[{"id":i,"file":fl,"facts":ft} for i,fl,ft in cases]
src=[
 ("pragma-jsdom","// @vitest-environment jsdom\nimport {it} from \"vitest\";"),
 ("pragma-browser","// @vitest-environment browser\nimport {it} from \"vitest\";"),
 ("testing-library","import {render} from \"@testing-library/react\";"),
 ("react-dom","import {createRoot} from \"react-dom/client\";"),
 ("happy-dom-registrator","GlobalRegistrator.register();"),
 ("playwright","import {chromium} from \"playwright\";"),
 ("document-call","const node=document.createElement(\"div\");"),
 ("window-listener","window.addEventListener(\"resize\",f);"),
 ("html-element-type","const e:HTMLElement|null=null;"),
 ("domain-document-variable","const document={id:1};const x=document.id;"),
 ("document-in-comment","// document.createElement is not used here\nconst x=1;"),
 ("document-in-string","const s=\"document.createElement\";const t=`window.location`;"),
 ("template-substitution","const s=`${document.body}`;"),
 ("typeof-guard","const has=typeof localStorage!==\"undefined\";"),
 ("unguarded-local-storage","localStorage.setItem(\"a\",\"b\");"),
 ("window-assignment","globalThis.window = fake;"),
 ("window-equality","if(window===undefined){}"),
 ("block-comment","/* HTMLElement */ const x=1;"),
 ("plain","import {it} from \"vitest\";\nit(\"x\",()=>{});"),
]
d["sources"]=[{"id":i,"text":t} for i,t in src]
d["imports"]=[c for c in d["imports"] if c["id"]!="namespace"]+[{"id":"namespace","text":"import * as bun from \"bun:test\";"}]
json.dump(d,open(path,"w",encoding="utf8"),ensure_ascii=False,indent=1)
