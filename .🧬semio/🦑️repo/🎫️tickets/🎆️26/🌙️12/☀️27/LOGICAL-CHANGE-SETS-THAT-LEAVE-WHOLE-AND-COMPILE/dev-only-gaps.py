"""🧪️ Crates that program code uses but Cargo.toml lists only for tests: rustc E0433 in every build that is not a test build of that crate (energy's editor, 30 December). Reads live only, compiles nothing. A use counts when neither it nor its module is behind `cfg(test)`; what is behind another cfg is left out.
Usage: python3 -I dev-only-gaps.py <text of the manifest path, or --all> [--stage=<name>]. Exit 0 none, 1 some."""
import importlib.util as iu,json,os,re,sys
C=os.path.dirname(os.path.abspath(__file__));z=iu.spec_from_file_location("rust_names_2",C+"/rust-names-2.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs);os.chdir(rs.ROOT)
stage=next((a[8:] for a in sys.argv if a.startswith("--stage=")),None);part=next((a for a in sys.argv[1:] if not a.startswith("--stage=")),"--all");S=os.path.expanduser("~/.local/share/semio/")+(stage or "")
new={p:open(f"{S}/tree/{p}",encoding="utf8").read() for p in json.load(open(S+"/stage.json",encoding="utf8"))["bases"] if os.path.isfile(f"{S}/tree/{p}")} if stage else {}
w=rs.World(new);found={};seen=0
def only_for_tests(text):
    """🧾️ Names under test dependencies and under no other table."""
    kinds={False:set(),True:set()}
    for head,body in zip(*[iter(re.split(r"(?m)^\s*\[+([^\[\]\n]+)\]+\s*$",re.sub(r"(?m)^\s*#.*$","",text))[1:])]*2):
        t=re.search(r"(^|\.)(dev-)?(?:build-)?dependencies(?:\.([\w-]+))?$",head.strip())
        if t and "workspace" not in head:kinds[bool(t[2])]|={t[3]} if t[3] else set(re.findall(r'(?m)^\s*"?([\w-]+)"?\s*[.=]',body))
    return {n.replace("-","_") for n in kinds[True]-kinds[False]}
for q in w.all_manifests():
    if part!="--all" and part not in q:continue
    names=only_for_tests(w.read(q) or "")
    if not names:continue
    for kind,root in w.roots(q):
        if kind not in("lib","bin"):continue
        seen+=1
        for m in w.crate(q,kind,root)["mods"]:
            if m["cfg"]:continue
            for row in m["uses"]:
                if row[0][0] in names and not row[2] and row[0][0] not in m["children"]:found.setdefault((row[4],row[0][0]),q)
            for key in("calls","mentions"):
                for row in m.get(key,()):
                    if row[0][0] in names and not row[-2] and row[0][0] not in m["children"]:found.setdefault((row[-1],row[0][0]),q)
print(len(found),"gaps in",seen,"crate targets with crates listed only for tests")
for (f,n),q in sorted(found.items()):print("test-only   ",n,"|",f[-100:],"|",q[-80:])
sys.exit(bool(found))
