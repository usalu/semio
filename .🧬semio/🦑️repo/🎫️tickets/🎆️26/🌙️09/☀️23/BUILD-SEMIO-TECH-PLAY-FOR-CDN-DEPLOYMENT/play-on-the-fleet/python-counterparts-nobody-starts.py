"""🐍️ Lists every tracked `🐍️.py` below a tests folder that no program text names: neither a file beside it, nor one in the folder above, nor any other tracked TypeScript, Rust, JavaScript or project file that names its folder together with `🐍️`. A text search: a runner that builds the name from parts is not seen. Usage: python3 -I python-counterparts-nobody-starts.py <checkout>"""
import collections,os,subprocess,sys
root=sys.argv[1];git=lambda *a:subprocess.run(["git","-C",root,*a],capture_output=True).stdout.decode("utf8","surrogateescape").split("\0")
py=[p for p in git("ls-files","-z","--","*🐍️.py") if p and "🎫️tickets" not in p and "🧪️tests" in p]
users=[p for p in git("grep","-zlF","🐍️","--","*.ts","*.tsx","*.mjs","*.js","*.rs","*project.json",":!*🎫️tickets*") if p]
near=collections.Counter(os.path.dirname(u) for u in users)
rest=[p for p in py if not near[os.path.dirname(p)] and not near[os.path.dirname(os.path.dirname(p))]]
far=[u for u in users if u]
text={}
for u in far:
    try:text[u]=open(os.path.join(root,u),encoding="utf8",errors="replace").read()
    except OSError:pass
lost=[p for p in rest if not any(os.path.basename(os.path.dirname(p))+"/🐍️.py" in t for t in text.values())]
print(len(py),"counterparts,",len(py)-len(lost),"named somewhere,",len(lost),"named by nothing");print(*sorted(lost),sep="\n")
