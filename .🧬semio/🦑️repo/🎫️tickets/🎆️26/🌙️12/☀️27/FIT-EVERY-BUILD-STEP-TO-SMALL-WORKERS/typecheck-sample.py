import json,os,random,re
R="/Users/ueli/Documents/semio/";M="🧰️framework/🛍️products/🦑️repo/🔨️modules/";LIB=(M+"📚️library/",M+"🤝️shared-worktree/","🧰️framework/🔨️modules/🏃️process/")
library=("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/","🧰️framework/🔨️modules/🏃️process/")
skip=re.compile(r'node_modules|/🤖️generated/|/🗑️generated/|📁️some|🧩️native-config|/📤️dist/|/dist/|/🎯️target/|🕸️bindings|🔌️plugin-modules|🧩️extension-modules|📺️renderer-modules|🌐️browser-bundles|^\.🧬semio|^Users/')
f=[l.rstrip("\n") for l in open("../index.txt",encoding="utf8")]
f=[x for x in f if x.endswith((".ts",".tsx",".mts")) and not skip.search(x) and os.path.exists(R+x)]
seen={x[len(R):] for x in json.load(open("errs.json"))["files"]};f=[x for x in f if x not in seen]
test=lambda x:"🧪️tests" in x or ".test." in x or "/🧪️" in x
def fixture(x):
    try: return bool(re.search(r'from\s+"[^"]+\.json"|fixtures|🧫️',open(R+x,encoding="utf8").read(200000)))
    except OSError: return False
kind={"library-code":[],"library-tests":[],"library-tests-fixtures":[],"ui-tsx":[],"plugins":[],"framework-other":[],"hub-and-sites":[]}
for x in f:
    if x.endswith(".tsx"): kind["ui-tsx"].append(x)
    elif x.startswith(LIB): kind["library-tests" if test(x) else "library-code"].append(x)
    elif x.startswith("✏️s/"): kind["plugins"].append(x)
    elif x.startswith("🧰️framework/"): kind["framework-other"].append(x)
    else: kind["hub-and-sites"].append(x)
tests=kind["library-tests"];random.seed(20261227);random.shuffle(tests)
kind["library-tests"],kind["library-tests-fixtures"]=[],[]
for x in tests:
    kind["library-tests-fixtures" if fixture(x) else "library-tests"].append(x)
size={"library-code":80,"library-tests":80,"library-tests-fixtures":100,"ui-tsx":80,"plugins":80,"framework-other":60,"hub-and-sites":40}
amb=R+M+"📚️library/📦️packages/🟦️typescript/bun-test-matchers.d.ts";report={}
for name,rows in kind.items():
    picked=random.sample(rows,min(size[name],len(rows)));inside=[x for x in picked if x.startswith(library)];outside=[x for x in picked if not x.startswith(library)]
    for part,files,project in (("l",inside,library[0]+"📦️packages/🟦️typescript/tsconfig.json"),("w",outside,"tsconfig.json")):
        if files: json.dump({"extends":R+project,"compilerOptions":{"noEmit":True,"incremental":False,"pretty":False,"typeRoots":[R+"node_modules/@types"]},"include":[],"files":[amb]+[R+x for x in files]},open(f"st-{name}-{part}.json","w"),ensure_ascii=False)
    report[name]=dict(universe=len(rows),sample=len(picked),library=len(inside),workspace=len(outside))
json.dump(report,open("strata.json","w"),indent=1)
for k,v in report.items(): print(k,v)
