"""H154: proof overlay of the staged files for idle fleet workers. usage: make-proof.py <test relpath>... ; prints proof test paths (checkout-relative). Reachable staged files are copied next to the test with imports rewritten (staged -> sibling copy, else absolute live path)."""
import os,re,sys,shutil,hashlib
ROOT="/Users/ueli/Documents/semio"
ST="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H154/stage"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H154/proof")
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def staged(rel): return os.path.isfile(os.path.join(ST,rel))
def src(rel): return os.path.join(ST,rel) if staged(rel) else os.path.join(ROOT,rel)
def resolve(rel,spec_):
    return os.path.relpath(os.path.normpath(os.path.join(ROOT,os.path.dirname(rel),spec_)),ROOT)
def main(tests):
    shutil.rmtree(OUT,ignore_errors=True)
    names={};
    def name(rel):
        if rel not in names:
            ext=os.path.splitext(rel)[1]
            names[rel]="f%d%s"%(len(names),ext)
        return names[rel]
    outs=[]
    for t in tests:
        base=os.path.join(OUT,hashlib.sha1(t.encode()).hexdigest()[:6]); names.clear()
        queue=[t];seen=set()
        while queue:
            rel=queue.pop()
            if rel in seen:continue
            seen.add(rel)
            text=open(src(rel),encoding="utf8").read()
            def sub(m):
                tgt=resolve(rel,m.group(2))
                if staged(tgt) and tgt!=rel:
                    queue.append(tgt); return m.group(1)+"./"+name(tgt)+m.group(3)
                return m.group(1)+os.path.join(ROOT,tgt)+m.group(3)
            text=spec.sub(sub,text)
            dest=os.path.join(base,name(rel)); os.makedirs(base,exist_ok=True)
            open(dest,"w",encoding="utf8").write(text)
        outs.append(os.path.relpath(os.path.join(base,name(t)),ROOT))
    print("\n".join(outs))
main(sys.argv[1:])
