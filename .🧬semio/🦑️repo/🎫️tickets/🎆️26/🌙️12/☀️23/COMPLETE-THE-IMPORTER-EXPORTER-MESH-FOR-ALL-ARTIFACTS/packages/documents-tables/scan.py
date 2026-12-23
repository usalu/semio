import pathlib,re,json,sys
ROOT=pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins")
ARTS=["✒️writer","📖️playbook","➗️mathematical","📜️imperative","🎞️animate","🎬️sequence","🏛️architect","📋️forms","🌿️vcs","🪵️sourcing","🪐️space","🎪️demonstrator"]
out={}
for a in ARTS:
    for root in ROOT.joinpath(a).rglob("🦀️.rs"):
        s=str(root)
        if "node_modules" in s or "/🧪️tests/" in s or not s.endswith("🚪️io/🦀️.rs"): continue
        base=root.parent
        t=root.read_text(errors="replace")
        ents=re.findall(r"(deserializer|serializer)_entry::<[^,]+,\s*((?:import|export)::[^>]+)>\((\w+)\)",t)
        decl_files=set(re.findall(r"#\[path = \"([^\"]+)\"\]",t))
        rel=str(base.relative_to(ROOT))
        out[rel]={"entries":[{"kind":k,"type":ty,"dialect":d} for k,ty,d in ents],"mounts":sorted(decl_files)}
    # leaves
for a in ARTS:
    for leaf in ROOT.joinpath(a).rglob("🦀️.rs"):
        s=str(leaf)
        if "node_modules" in s or "/🧪️tests/" in s: continue
        if "/📥️import/" not in s and "/📤️export/" not in s: continue
        if "/🗿️artifacts/" not in s: continue
        t=leaf.read_text(errors="replace")
        rel=str(leaf.relative_to(ROOT))
        # find the io root for this leaf
        io=s.split("/🚪️io/")[0]+"/🚪️io"
        sub=s.split("/🚪️io/")[0]
        out.setdefault("LEAVES",{})[rel]={
          "lines":t.count("\n"),
          "todo":bool(re.search(r"todo!|unimplemented!|not yet implemented|TODO",t)),
          "fidelity":re.findall(r"IoFidelity::(\w+)",t),
          "diag_nonempty":bool(re.search(r"diagnostics:\s*(?!Vec::new\(\))\S",t)),
          "stdio_crates":sorted(set(re.findall(r"semio_s_artifact_stdio_\w+",t))),
          "structs":re.findall(r"pub struct (\w+)",t),
          "tests_dir":str(leaf.parent/"🧪️tests") if (leaf.parent/"🧪️tests").exists() else None,
        }
json.dump(out,open(sys.argv[1],"w"),ensure_ascii=False,indent=1)
print(len(out))
