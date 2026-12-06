"""🧶️ Independent oracle of `repo stage cargo`: applies the stage of one case to a copy of the live tree and runs plain `cargo` with the arguments of the case there; prints `{"status": "passed"|"failed"}` from the exit status of cargo.

Usage: python3 -I 🐍️.py <fixture.json> <case name>
See https://doc.rust-lang.org/cargo/commands/cargo-check.html
"""
import json,os,subprocess,sys,tempfile

def main(fixture,name):
    data=json.load(open(fixture,encoding="utf-8"))
    case=next(row for row in data["cases"] if row["name"]==name)
    tree={**data["live"],**case["stage"]}
    with tempfile.TemporaryDirectory() as root:
        for path,text in tree.items():
            target=os.path.join(root,path);os.makedirs(os.path.dirname(target),exist_ok=True)
            with open(target,"w",encoding="utf-8") as handle:handle.write(text)
        run=subprocess.run(["cargo",*case["arguments"]],cwd=root,capture_output=True,text=True,env={**os.environ,"CARGO_TARGET_DIR":os.path.join(root,"target-oracle")})
    print(json.dumps({"status":"passed" if run.returncode==0 else "failed"}))

main(sys.argv[1],sys.argv[2])
