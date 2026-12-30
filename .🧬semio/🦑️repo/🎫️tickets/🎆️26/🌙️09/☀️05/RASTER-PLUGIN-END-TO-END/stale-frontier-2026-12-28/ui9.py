import sys,os,re
B=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
def sub(p,a,b):
    f=B+p
    if not os.path.exists(f): return
    s=open(f).read()
    if s.count(a)!=1: print("skipped",p,a[:50],s.count(a)); return
    open(f,'w').write(s.replace(a,b))
sub("🧭️TiledMapHost/🌐️geocoder/🟦️.ts",'url.searchParams.set("lang", language.startsWith("de") ? "de" : "en");','for (const spoken of ["de", "en"]) if (language.startsWith(spoken)) url.searchParams.set("lang", spoken);')
p="🛠️ShellHelpers/🖋️vector-picture/🟦️.ts"
if os.path.exists(B+p) and 'const language = locale.toLowerCase().startsWith("de") ? "de" : "en";' in open(B+p).read():
    sub(p,'''  const language = locale.toLowerCase().startsWith("de") ? "de" : "en";
  return VECTOR_PICTURE_LABELS_V1[key][language].replace(''','''  return localizedLabelTextV1(VECTOR_PICTURE_LABELS_V1[key], locale).replace(''')
    s=open(B+p).read(); m=re.search(r"^import ",s,re.M); i=m.start() if m else s.index("*/\n")+3
    if not re.search(r'import \{[^}]*localizedLabelTextV1',s): open(B+p,'w').write(s[:i]+'import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";\n'+s[i:])
