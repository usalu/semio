"""H265: after make-stage-proof.py, points the bootstrap toolchain proof test at the STAGED 🐚️.sh/🔵️.ps1 (proof folder g<N>) and at the live files it reads through import.meta.dir. usage: patch-proof.py <proof-dir>"""
import os,re,sys
proof=os.path.abspath(sys.argv[1]);boot="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap"
for group in sorted(os.listdir(proof)):
    path=os.path.join(proof,group,"🟦️.ts")
    if not os.path.isfile(path): continue
    text=open(path,encoding="utf8").read()
    if "🥾️bootstrap" not in text: continue
    holder=next(g for g in os.listdir(proof) if os.path.isfile(os.path.join(proof,g,"🐚️.sh")))
    text=re.sub(r'join\(root,\s*"[^"]*/🥾️bootstrap/(🐚️\.sh|🔵️\.ps1)"\)',lambda m:'resolve(import.meta.dir,"../%s/%s")'%(holder,m.group(1)),text)
    text=re.sub(r'resolve\(import\.meta\.dir,\s*"\.\./\.\./(🐚️\.sh|🔵️\.ps1)"\)',lambda m:'resolve(import.meta.dir,"../%s/%s")'%(holder,m.group(1)),text)
    text=text.replace('resolve(import.meta.dir,"../../','resolve("%s/'%boot)
    open(path,"w",encoding="utf8").write(text)
    print("patched",group)
