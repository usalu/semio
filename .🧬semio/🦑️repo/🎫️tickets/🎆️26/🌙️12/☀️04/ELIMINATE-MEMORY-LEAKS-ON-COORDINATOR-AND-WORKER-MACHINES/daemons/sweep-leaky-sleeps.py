"""🔎️ Lists every abort listener added next to a timer (a sleep, pause or delay helper) whose surrounding text never removes it again, skipping tests and build output."""
import os,re,sys
ROOT=sys.argv[1];SKIP={"node_modules","dist","target",".cache",".git",".🧬semio",".nx"}
ADD=re.compile(r'addEventListener\(\s*["\']abort["\']')
for base,dirs,files in os.walk(ROOT):
    dirs[:]=[d for d in dirs if d not in SKIP]
    if "🧪️tests" in base or "/tests" in base:continue
    for name in files:
        if not re.search(r'\.(ts|tsx|mts|js|mjs|cjs)$',name) or ".test." in name:continue
        path=os.path.join(base,name)
        try:text=open(path,encoding="utf8").read()
        except Exception:continue
        for m in ADD.finditer(text):
            window=text[max(0,m.start()-500):m.end()+300]
            if "setTimeout" in window and "removeEventListener" not in window and "sleepUnlessAborted" not in window:
                line=text.count("\n",0,m.start())+1
                print(f"{os.path.relpath(path,ROOT)}:{line}")
