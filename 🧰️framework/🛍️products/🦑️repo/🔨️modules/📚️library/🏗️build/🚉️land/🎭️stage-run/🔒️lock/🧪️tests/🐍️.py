"""🪤️ Independent oracle of `repo stage lock`: applies the stage of one case to a copy of the live tree, runs plain `cargo generate-lockfile --offline` per expected workspace and prints the package set of each regenerated lock as `cargo metadata --offline --locked` resolves it (cargo itself is the reader, no TOML code of ours).

Usage: python3 -I 🐍️.py <fixture.json> <case name>
See https://doc.rust-lang.org/cargo/commands/cargo-generate-lockfile.html
"""
import json,os,subprocess,sys,tempfile

def main(fixture,name):
    data=json.load(open(fixture,encoding="utf-8"))
    case=next(row for row in data["cases"]+data["stale"] if row["name"]==name)
    tree={**data["live"]}
    for path,text in case["stage"].items():
        if text is None:tree.pop(path,None)
        else:tree[path]=text
    out={}
    with tempfile.TemporaryDirectory() as root:
        for path,text in tree.items():
            target=os.path.join(root,path);os.makedirs(os.path.dirname(target),exist_ok=True)
            with open(target,"w",encoding="utf-8") as handle:handle.write(text)
        for workspace in case["workspaces"]:
            lock=os.path.join(root,workspace,"Cargo.lock")
            if os.path.exists(lock):os.remove(lock)
            run=subprocess.run(["cargo","generate-lockfile","--offline","--manifest-path",os.path.join(root,workspace,"Cargo.toml")],capture_output=True,text=True)
            if run.returncode!=0:sys.exit(run.stderr)
            listing=subprocess.run(["cargo","metadata","--offline","--locked","--format-version","1","--manifest-path",os.path.join(root,workspace,"Cargo.toml")],capture_output=True,text=True)
            if listing.returncode!=0:sys.exit(listing.stderr)
            document=json.loads(listing.stdout);names={row["id"]:(row["name"],row["version"]) for row in document["packages"]}
            out[workspace+"/Cargo.lock"]=sorted([*names[node["id"]],sorted(names[dep][0] for dep in node["dependencies"])] for node in document["resolve"]["nodes"])
    print(json.dumps(out,ensure_ascii=False,sort_keys=True))

main(sys.argv[1],sys.argv[2])
