import re,subprocess,sys,os
root="/Users/ueli/Documents/semio"
crate="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏁️close-maintenance/📦️packages/🦀️rust/Cargo.toml"
toml=open(os.path.join(root,crate)).read()
deps=toml.split("[dependencies]\n")[1]
mine=set()
for l in deps.strip().split("\n"):
    m=re.match(r"([A-Za-z0-9_-]+)\s*=",l)
    if not m: continue
    pk=re.search(r'package\s*=\s*"([^"]+)"',l)
    mine.add(pk.group(1) if pk else m.group(1))
NEW="semio-plugin-instance-close-maintenance"
def pname(line):
    return re.match(r'\s*"([^" ]+)',line).group(1)
files=subprocess.run(["grep","-rl","--include=Cargo.lock",'name = "semio-plugin-instance-app"',".","--exclude-dir=node_modules","--exclude-dir=target"],cwd=root,capture_output=True,text=True).stdout.split("\n")
done=0
for f in files:
    if not f or "🎫️tickets" in f or f.startswith("./.cache"): continue
    p=os.path.join(root,f)
    s=open(p).read()
    if NEW in s: continue
    parts=s.split("\n[[package]]\n")
    head,blocks=parts[0],parts[1:]
    app=next(i for i,b in enumerate(blocks) if b.startswith('name = "semio-plugin-instance-app"\n'))
    ab=blocks[app]
    pre,rest=ab.split("dependencies = [\n")
    deplines,post=rest.split("\n]",1)
    dl=deplines.split("\n")
    nd=[l for l in dl if pname(l) in mine]
    missing=mine-{pname(l) for l in dl}
    if missing:
        print(f,"missing",missing)
        continue
    newblock='name = "%s"\nversion = "0.1.0"\ndependencies = [\n%s\n]\n'%(NEW,"\n".join(nd))
    # app deps insert
    ins=' "%s",'%NEW
    k=next((i for i,l in enumerate(dl) if pname(l)>NEW),len(dl))
    dl.insert(k,ins)
    blocks[app]=pre+"dependencies = [\n"+"\n".join(dl)+"\n]"+post
    # insert new block sorted
    j=next((i for i,b in enumerate(blocks) if re.match(r'name = "([^"]+)"',b).group(1)>NEW),len(blocks))
    # ensure block ends the same way as neighbors (trailing newline handling)
    nb=newblock if j<len(blocks) else newblock.rstrip("\n")+"\n"
    if j==len(blocks):
        blocks[-1]=blocks[-1].rstrip("\n")+"\n"
        nb=newblock.rstrip("\n")+"\n"
        blocks.append(nb)
    else:
        blocks.insert(j,newblock.rstrip("\n")+"\n")
    out=head+"".join("\n[[package]]\n"+b for b in blocks)
    open(p,"w").write(out)
    done+=1
print("updated",done)
