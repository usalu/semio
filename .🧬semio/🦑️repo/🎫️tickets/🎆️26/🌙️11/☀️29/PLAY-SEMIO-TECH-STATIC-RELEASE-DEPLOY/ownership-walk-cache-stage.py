#!/usr/bin/env python3
import json, os, re, shutil, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = Path(__file__).resolve().parents[7]
STAGE = HERE / "🗑️generated" / "o"
SRC = HERE / "ownership-walk-cache-src"
LIB = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
WR = LIB + "⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/🗝️walk-record/"
BOOT = LIB + "🏗️build/🚀️bootstrap/🟦️.ts"
READ = LIB + "🏗️build/📸️snapshot/📌️read/🟦️.ts"
CHECKOUT = [BOOT, READ]
NEW = {
    WR + "🟦️.ts": "main.ts",
    WR + "🧬️schema/🔣️.json": "schema.json",
    WR + "🔌️live/🟦️.ts": "live.ts",
    WR + "🧪️tests/🟦️.ts": "test.ts",
    WR + "🧪️tests/🔣️.json": "fixture.json",
    WR + "🧪️tests/🐍️.py": "oracle.py",
}
LIVE_IMPORT = "../../⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/🗝️walk-record/🔌️live/🟦️.ts"

BOOT_OPEN_OLD = r'''walkStartedAt=Date.now(),journal=publishReceipt||cheap?undefined:dependencyVouchV1(workspace,scope,actualControl.signal),fast=await profilePhaseV1("dependencies.verify",()=>generation.verifyJavascriptDependencyGenerationReceiptV1(workspace,context,actualControl,scope,undefined,journal?{vouch:journal.open}:{}));'''
BOOT_OPEN_NEW = r'''walkStartedAt=Date.now(),journal=publishReceipt||cheap?undefined:dependencyVouchV1(workspace,scope,actualControl.signal),walkRecord=publishReceipt?undefined:await profilePhaseV1("dependencies.record-open",async()=>(await import("''' + LIVE_IMPORT + r'''")).liveVerifiedWalkV1({workspace,store,context,control:actualControl,check,base,scope,environment:process.env})),reused=await profilePhaseV1("dependencies.reuse",async()=>walkRecord?.reuse()),fast=reused??await profilePhaseV1("dependencies.verify",()=>generation.verifyJavascriptDependencyGenerationReceiptV1(workspace,context,actualControl,scope,undefined,journal?{vouch:journal.open}:{}));'''

BOOT_CONFIRM_OLD = r'''const confirmed=walk&&!cached?await confirmWalk():await profilePhaseV1("dependencies.recheck",()=>generation.verifyJavascriptDependencyGenerationReceiptV1(workspace,context,actualControl,scope,undefined,{recheck:true,...(journal?{vouch:journal.open}:{})}));if(("sha256" in confirmed?confirmed.sha256:undefined)!==owner.sha256)throw new Error("Current parser Source-owner custody changed");'''
BOOT_CONFIRM_NEW = r'''const confirmed=reused??(walk&&!cached?await confirmWalk():await profilePhaseV1("dependencies.recheck",()=>generation.verifyJavascriptDependencyGenerationReceiptV1(workspace,context,actualControl,scope,undefined,{recheck:true,...(journal?{vouch:journal.open}:{})})));if(("sha256" in confirmed?confirmed.sha256:undefined)!==owner.sha256)throw new Error("Current parser Source-owner custody changed");if(walk&&walkRecord)await profilePhaseV1("dependencies.record",()=>walkRecord.record(walk!));'''

READ_OLD = '''/** 🔑️ The part of a job key that names the snapshot:'''
READ_NEW = '''/** 🧷️ The immutable lane a command runs in: the digest of its consistent cut, its generation, its physical folder and the live checkout, when the environment marker names the receipt digest and the workspace of the command is the lane folder itself, never the live tree, which moves. Nothing otherwise, so a fact recorded about a lane stays valid exactly while its digest and generation stand.
 * @see ../../../⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/🗝️walk-record/🔌️live/🟦️.ts */
export function snapshotLaneIdentityV1(receipt:Readonly<{digest:string;consistent:boolean;generation?:number;liveRoot:string;snapshotRoot:string}>|undefined,marker:string|undefined,workspace:string):Readonly<{digest:string;generation:string;root:string;liveRoot:string}>|undefined{
 if(receipt===undefined||!receipt.consistent||receipt.digest!==marker||!DIGEST.test(receipt.digest))return undefined;
 const root=physical(receipt.snapshotRoot);
 return physical(workspace)===root&&root!==physical(receipt.liveRoot)?Object.freeze({digest:receipt.digest,generation:String(receipt.generation??"none"),root,liveRoot:receipt.liveRoot}):undefined;
}

/** 🔑️ The part of a job key that names the snapshot:'''

EDITS = {
    BOOT: [(BOOT_OPEN_OLD, BOOT_OPEN_NEW), (BOOT_CONFIRM_OLD, BOOT_CONFIRM_NEW)],
    READ: [(READ_OLD, READ_NEW)],
}


def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:100])
    return text.replace(old, new)


def balance(text):
    return tuple(text.count(a) - text.count(b) for a, b in ("{}", "()", "[]"))


def delta(old, new):
    return tuple(x - y for x, y in zip(balance(new), balance(old)))


def build(read):
    out = {}
    for rel, edits in EDITS.items():
        text = read(rel)
        for old, new in edits:
            text = sub(text, old, new)
        out[rel] = text
    for rel, name in NEW.items():
        out[rel] = (SRC / name).read_text(encoding="utf-8")
    return out


def resolves(rel, spec, out):
    target = Path(os.path.normpath(Path(rel).parent / spec)).as_posix()
    return target in out or (ROOT / target).exists()


def exported(target, name, out):
    if target in out:
        text = out[target]
    elif (ROOT / target).exists():
        text = (ROOT / target).read_text(encoding="utf-8")
    else:
        return False
    return re.search(r"export\s[^;\n]*\b" + re.escape(name) + r"\b", text) is not None or re.search(r"export\s*\{[^}]*\b" + re.escape(name) + r"\b", text) is not None


def verify(out, read):
    for rel, edits in EDITS.items():
        live = read(rel)
        want = tuple(sum(values) for values in zip(*[delta(old, new) for old, new in edits]))
        have = tuple(x - y for x, y in zip(balance(out[rel]), balance(live)))
        assert have == want, (rel, have, want)
        assert out[rel].count("walkRecord") >= 4 or rel == READ
    for rel in NEW:
        assert not (ROOT / rel).exists(), rel
    for rel in out:
        assert len(str(STAGE / "tree" / rel)) < 256, rel
        assert len(rel) < 256
    for rel in NEW:
        text = out[rel]
        if rel.endswith(".json"):
            json.loads(text)
        if rel.endswith(".py"):
            compile(text, rel, "exec")
        if rel.endswith(".ts"):
            assert text.count("{") == text.count("}") and text.count("(") == text.count(")") and text.count("[") == text.count("]"), rel
            assert "console.log" not in text and "TODO" not in text, rel
    emojis = []
    for rel in out:
        if rel.endswith(".ts") and rel in NEW:
            emojis += [(m.group(1), rel) for m in re.finditer(r"/\*\* (\S+) ", out[rel])]
    seen = {}
    for emoji, rel in emojis:
        assert emoji not in seen, (emoji, rel, seen[emoji])
        seen[emoji] = rel
    imports = 0
    for rel in list(NEW) + [BOOT]:
        if not rel.endswith(".ts"):
            continue
        text = out[rel]
        specs = set(re.findall(r'from\s*"(\.[^"]+)"', text)) | (set(re.findall(r'import\("(\.[^"]+)"\)', text)) if rel == BOOT else set())
        if rel == BOOT:
            specs = {LIVE_IMPORT}
        for spec in specs:
            assert resolves(rel, spec, out), (rel, spec)
            imports += 1
        for names, spec in re.findall(r'import\s*(?:type\s*)?\{([^}]*)\}\s*from\s*"(\.[^"]+)"', text):
            if rel == BOOT or spec.endswith(".json"):
                continue
            target = Path(os.path.normpath(Path(rel).parent / spec)).as_posix()
            for item in names.split(","):
                name = re.sub(r"^type\s+", "", item.strip()).split(" as ")[0].strip()
                if name:
                    assert exported(target, name, out), (rel, spec, name)
    schema = json.loads(out[WR + "🧬️schema/🔣️.json"])
    protocol = schema["$defs"]["Protocol"]["const"]
    texts = schema["$defs"]["Texts"]["const"]
    assert list(texts["en"]) == list(texts["de"])
    assert all(field in texts["en"] for field in protocol["keyOrder"])
    for name in re.findall(r'say\("(\w+)"', out[WR + "🔌️live/🟦️.ts"]):
        assert name in texts["en"], name
    for placeholder in texts["en"].values():
        assert "{value}" in placeholder
    for placeholder in texts["de"].values():
        assert "{value}" in placeholder
    assert protocol["verifier"] in out[WR + "🧪️tests/🔣️.json"]
    fixture = json.loads(out[WR + "🧪️tests/🔣️.json"])
    assert all(row["expect"].get("reason", "miss") in texts["en"] or row["expect"]["status"] == "hit" for row in fixture["cases"])
    required = {"hit", "miss on lane digest change", "miss on dependency generation change", "miss on bound generation change", "miss on lane link drift", "miss on vanished lane link", "miss on record without the links of a required scope", "miss on verifier protocol change", "miss on truncated record"}
    assert required <= {row["name"] for row in fixture["cases"]}
    assert fixture["coverage"]["cases"][1]["rows"][0][0] == fixture["coverage"]["roots"][0]
    run = subprocess.run([sys.executable, "-I", str(SRC / "oracle.py"), str(SRC / "fixture.json"), str(SRC / "schema.json")], capture_output=True, text=True, check=True)
    answer = json.loads(run.stdout)
    for row in fixture["cases"]:
        assert answer["verdicts"][row["name"]] == row["expect"], (row["name"], answer["verdicts"][row["name"]])
    for row in fixture["coverage"]["cases"]:
        assert answer["coverage"][row["name"]] == row["uncovered"], row["name"]
    return imports


def main():
    if "--dry" in sys.argv:
        out = build(lambda rel: (ROOT / rel).read_text(encoding="utf-8"))
        imports = verify(out, lambda rel: (ROOT / rel).read_text(encoding="utf-8"))
        print(f"dry run ok: {len(out)} files, {imports} import specifiers resolved")
        return
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), *CHECKOUT], cwd=ROOT, check=True)
    read = lambda rel: (STAGE / "tree" / rel).read_text(encoding="utf-8")
    out = build(read)
    verify(out, read)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
