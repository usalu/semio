"""🧭️ Independent Python reading of what the files under `walked` import, statically or by `import()` with a literal path: the build files among them that the list does not cover. Usage: python3 -I 🐍️.py <checkout>"""
import json,os,re,sys
R=sys.argv[1].rstrip("/")+"/";HERE=os.path.dirname(os.path.abspath(__file__))
L=json.load(open(os.path.join(HERE,"..","..","🔣️.json"),encoding="utf8"));BUILD="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
STATIC=re.compile(r"""^[ \t]*(?:import|export)\b(?![ \t]+type\b)(?:[^;'"]*?\bfrom[ \t]*)?[ \t]*["'](\.{1,2}/[^"']+)["']""",re.M)
LAZY=re.compile(r"""(?<!typeof )(?<![.\w])import\([ \t]*["'](\.{1,2}/[^"']+)["'][ \t]*[,)]""")
found=set()
for walked in L["walked"]:
    text="\n".join(line for line in open(R+walked,encoding="utf8").read().split("\n") if not line.lstrip().startswith(("*","//","/**")))
    for specifier in STATIC.findall(text)+LAZY.findall(text):
        file=os.path.normpath(os.path.join(os.path.dirname(walked),specifier)).replace(os.sep,"/")
        if file.startswith(BUILD) and file.endswith((".ts",".tsx",".mjs",".js")) and os.path.isfile(R+file) and not file.startswith(tuple(L["folders"])): found.add(file[len(BUILD):])
print(json.dumps(sorted(found)))
