import sys,os,re,glob,shutil,subprocess,json
copy,patch,work=sys.argv[1:]
E="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
shutil.rmtree(work,ignore_errors=True)
def bring(rel):
    s,d=os.path.join(copy,rel),os.path.join(work,rel)
    if os.path.isdir(s): shutil.copytree(s,d,dirs_exist_ok=True)
    elif os.path.exists(s): os.makedirs(os.path.dirname(d),exist_ok=True); shutil.copy(s,d)
text=open(patch,encoding="utf-8").read()
bring(E+"/🧪️tests")
for m in re.findall(r"(?m)^\+\+\+ b/([^\t\n]+)",text): bring(m)
subprocess.run(["patch","-s","-p1","-F0","-d",work,"-i",patch],check=True)
bad=[];n=0
for m in re.findall(r"(?m)^\+\+\+ b/([^\t\n]+Cargo\.toml)",text):
    body=open(os.path.join(work,m),encoding="utf-8").read(); base=os.path.dirname(os.path.join(work,m))
    for p in re.findall(r'path = "([^"]+)"',body):
        t=os.path.normpath(os.path.join(base,p)); n+=1
        if not (os.path.exists(t) or os.path.exists(os.path.join(copy,os.path.relpath(t,work)))): bad.append((m[-60:],p[-80:]))
    ws=open(os.path.join(copy,"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"),encoding="utf-8").read()+open(os.path.join(work,"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"),encoding="utf-8").read()
    for dep in re.findall(r"(?m)^([\w-]+) = \{ workspace = true",body):
        if not re.search(r"(?m)^(\[workspace\.dependencies\.%s\]|%s\s*=)"%(dep,dep),ws): bad.append((m[-60:],"no workspace dependency "+dep))
for f in glob.glob(work+"/"+E+"/🧪️tests/**/*.rs",recursive=True):
    src=re.sub(r"(?m)^\s*//.*$","",open(f,encoding="utf-8").read())
    for p in re.findall(r'#\[path\s*=\s*"([^"]+)"\]|(?:include|include_str|include_bytes)!\(\s*"([^"]+)"',src):
        rel=p[0] or p[1]; t=os.path.normpath(os.path.join(os.path.dirname(f),rel)); n+=1
        if not (os.path.exists(t) or os.path.exists(os.path.join(copy,os.path.relpath(t,work)))): bad.append((f[-60:],rel))
print("checked",n,"references; missing:",bad[:8])
