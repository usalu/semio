"""🚫️ Independent Python oracle of `🔣️.json`: the environment a job inherits and which folders are copies of another checkout's store. Usage: python3 -I 🐍️.py"""
import json,os,sys,tempfile
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
REMOVED=("SEMIO_REPO_SEAL","SEMIO_REPO_STORED_ROOT","SEMIO_SEALED_","SEMIO_READY_","SEMIO_REPO_INSTALL_","SEMIO_REPO_SELF_REINSTALL","SEMIO_CACHE_BACKGROUND")
job={name:value for name,value in F["environment"]["inherited"].items() if not name.startswith(REMOVED)}
job.update({"SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_REPO_SEAL":"sealed","SEMIO_REPO_STORED_ROOT":"/copy"})
MARKS={"inside":lambda root:os.path.join(root,".land-overlay"),"beside":lambda root:root+".remote-owned","besideBase":lambda root:os.path.dirname(root)+".checkout"}
def link(target,path):
    if sys.platform=="win32":
        import _winapi;_winapi.CreateJunction(target,path)
    else: os.symlink(target,path)
copies=[]
for row in F["copies"]:
    with tempfile.TemporaryDirectory() as temporary:
        live=os.path.join(temporary,"live","cache");root=os.path.join(temporary,"base","copy");os.makedirs(live);os.makedirs(root)
        link(live,os.path.join(root,"cache")) if row["store"]=="linked" else os.makedirs(os.path.join(root,"cache"))
        if row["mark"]: open(MARKS[row["mark"]](root),"w").write("1")
        marked=any(os.path.exists(mark(root)) for mark in MARKS.values())
        copies.append(marked and not os.path.realpath(os.path.join(root,"cache")).startswith(os.path.realpath(root)+os.sep))
print(json.dumps({"job":job,"copies":copies}))
