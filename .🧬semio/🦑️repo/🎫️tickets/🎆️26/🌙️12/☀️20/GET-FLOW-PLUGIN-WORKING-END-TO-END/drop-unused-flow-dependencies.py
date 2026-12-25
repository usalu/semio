"""✂️ Drops unused csv, md and txt dependencies of Flow and takes the graph snapshot crate: drop-unused-flow-dependencies.py <repository root>/"""
import os,re,sys
root=sys.argv[1]
G=None
for r,d,f in os.walk(root+"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph"):
    d[:]=[x for x in d if x not in("node_modules","target")]
    if "Cargo.toml" in f and 'name = "semio-s-artifact-stdio-semio-graph-snapshot"' in open(r+"/Cargo.toml").read():G=os.path.relpath(r,root)
print(G)
A="✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow"
for base in (A,"🌎️hub/🧩️compositions/🌊️flow"):
    for r,d,f in os.walk(root+base):
        d[:]=[x for x in d if x not in("node_modules","target",".cache")]
        for x in f:
            p=r+"/"+x
            if x=="Cargo.toml" and p!=root+A+"/Cargo.toml":
                t=open(p).read();u=re.sub(r"(?m)^semio-s-artifact-stdio-(csv|md|txt) = \{ workspace = true \}\n","",t).replace("semio-s-artifact-stdio-semio-graph = { workspace = true }","semio-s-artifact-stdio-semio-graph-snapshot = { workspace = true }")
                if u!=t:open(p,"w").write(u);print("toml",re.search(r'name = "(.*?)"',t).group(1))
            elif x.endswith(".rs"):
                t=open(p).read();u=re.sub(r"\bsemio_s_artifact_stdio_semio_graph::schema::snapshot","semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot",t)
                if u!=t:open(p,"w").write(u);print("rs",p[-70:])
p=root+A+"/Cargo.toml";t=open(p).read()
t=re.sub(r"\[workspace\.dependencies\.semio-s-artifact-stdio-(csv|md|txt)\]\n(?:(?!\[).*\n)*","",t)
m=re.search(r"\[workspace\.dependencies\.semio-s-artifact-stdio-semio-graph\]\npath = \"(.*?)\"",t);print("graph entry",bool(m))
rel=os.path.relpath(G,A)
if m:t=t.replace(m.group(0),f'[workspace.dependencies.semio-s-artifact-stdio-semio-graph-snapshot]\npath = "{rel}"')
elif "semio-graph-snapshot" not in t:print("INLINE?",re.findall(r"(?m)^.*semio-graph.*$",t))
open(p,"w").write(t)
p=root+"🌎️hub/Cargo.toml";t=open(p).read()
if "semio-s-artifact-stdio-semio-graph-snapshot =" not in t:
    k=re.search(r"(?m)^semio-s-artifact-stdio-semio-graph = .*\n",t).group(0)
    open(p,"w").write(t.replace(k,k+f'semio-s-artifact-stdio-semio-graph-snapshot = {{ path = "../{G}" }}\n'))
