"""H277: builds a proof overlay of staged stages. usage (cwd = checkout): make-proof.py <out-dir> <stage-dir>... [+<live path relative to the checkout: a file or folder copied into the overlay so it imports the staged modules>]...; later stages override earlier ones. Copies every staged file to <out>/g/... (REL of the generations folder shortened to g) and rewrites every relative import / new URL(...) so that it points at the staged file when the stage holds the target and at the live file otherwise. Prints nothing; the test files are listed by find."""
import os,re,shutil,sys
ROOT=os.getcwd();out=os.path.abspath(sys.argv[1]);stages=[os.path.abspath(s) for s in sys.argv[2:] if not s.startswith('+')];extras=[s[1:] for s in sys.argv[2:] if s.startswith('+')]
GEN="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations"
shutil.rmtree(out,ignore_errors=True)
staged={}
for st in stages:
    base=os.path.join(st,"tree")
    for dp,_,fs in os.walk(base):
        for f in fs:
            full=os.path.join(dp,f);rel=os.path.relpath(full,base);staged[rel]=full
for rel in extras:
    full=os.path.join(ROOT,rel)
    if os.path.isdir(full):
        for dp,_,fs in os.walk(full):
            for f in fs:staged.setdefault(os.path.relpath(os.path.join(dp,f),ROOT),os.path.join(dp,f))
    else:staged.setdefault(rel,full)
def home(rel):
    return os.path.join(out,"g",os.path.relpath(rel,GEN)) if rel.startswith(GEN+"/") else os.path.join(out,"x",rel)
PAT=re.compile(r'((?:from\s*|import\s*\(?\s*|new URL\(\s*)(["\']))(\.{1,2}/[^"\']+)(\2)')
for rel,full in sorted(staged.items()):
    dest=home(rel);os.makedirs(os.path.dirname(dest),exist_ok=True)
    if not rel.endswith((".mjs",".ts",".mts")):
        shutil.copyfile(full,dest);continue
    text=open(full,encoding="utf8").read()
    def fix(m):
        target=os.path.normpath(os.path.join(os.path.dirname(rel),m.group(3)))
        if target in staged:aim=home(target)
        elif os.path.isdir(os.path.join(ROOT,target)) or os.path.exists(os.path.join(ROOT,target)):aim=os.path.join(ROOT,target)
        else:aim=home(target)
        r=os.path.relpath(aim,os.path.dirname(dest))
        if not r.startswith("."):r="./"+r
        return m.group(1)+r+m.group(4)
    open(dest,"w",encoding="utf8").write(PAT.sub(fix,text))
