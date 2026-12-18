import json,sys,tomllib,pathlib,fnmatch,tempfile

def read(case):
    with tempfile.TemporaryDirectory() as tmp:
        root=pathlib.Path(tmp)
        for path,text in case["files"].items():
            (root/path).parent.mkdir(parents=True,exist_ok=True);(root/path).write_text(text)
        table=tomllib.loads((root/"Cargo.toml").read_text())
        ws=table.get("workspace",{});excluded=[str(pathlib.PurePosixPath(e)) for e in ws.get("exclude",[])]
        packages,faults,seen=[],[],set()
        if "package" in table: packages.append((table["package"]["name"],"."));seen.add(".")
        for pattern in ws.get("members",[]):
            glob=any(c in pattern for c in "*?[")
            paths=[p for p in sorted(root.glob(pattern)) if p.is_dir()] if glob else [root/pattern]
            for directory in paths:
                local=directory.relative_to(root).as_posix()
                if local in seen or any(fnmatch.fnmatchcase(local,e) for e in excluded): continue
                seen.add(local)
                manifest=directory/"Cargo.toml"
                if not manifest.exists():
                    if not glob: faults.append((local,"missing"))
                    continue
                try: parsed=tomllib.loads(manifest.read_text())
                except Exception: faults.append((local,"unreadable"));continue
                if "package" not in parsed: faults.append((local,"virtual"));continue
                if not isinstance(parsed["package"].get("name"),str): faults.append((local,"nameless"));continue
                packages.append((parsed["package"]["name"],local))
        return {"packages":sorted([list(p) for p in packages]),"faults":sorted([list(f) for f in faults])}
print(json.dumps([read(c) for c in json.load(sys.stdin)["members"]]))
