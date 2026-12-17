import tomllib, os, sys, re
root = "/home/deck/semio"
w5 = root + "/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d"
s5 = w5 + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
mut = s5 + "/🧬️schema/🧬️mutations"
host = mut + "/🌱create-part/🧪️tests/🌱️appends-part-c/📦️packages/🦀️rust"
out = sys.argv[1]
RET = os.environ.get("M5SRC", "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated/sel5d13-src")
listed = len(sys.argv) > 2 and sys.argv[2] == "listed"
ws = tomllib.load(open(w5 + "/Cargo.toml", "rb"))["workspace"]["dependencies"]
real = tomllib.load(open(host + "/Cargo.toml", "rb"))
def resolve(name, spec):
    if isinstance(spec, dict) and spec.get("workspace"):
        base = dict(ws[name]) if isinstance(ws[name], dict) else {"version": ws[name]}
        if "path" in base: base["path"] = os.path.normpath(os.path.join(w5, base["path"]))
        base["features"] = base.get("features", []) + list(spec.get("features", []))
        if not base["features"]: del base["features"]
        if spec.get("optional"): base["optional"] = True
        return base
    if isinstance(spec, dict) and "path" in spec:
        spec = dict(spec); spec["path"] = os.path.normpath(os.path.join(host, spec["path"]))
    return spec
def fmt(name, spec):
    if isinstance(spec, str): return f'{name} = "{spec}"'
    parts = []
    for k, v in spec.items():
        if isinstance(v, bool): parts.append(f"{k} = {str(v).lower()}")
        elif isinstance(v, list): parts.append(f"{k} = [" + ", ".join(f'"{x}"' for x in v) + "]")
        else: parts.append(f'{k} = "{v}"')
    return f"{name} = {{ {', '.join(parts)} }}"
lines = ['[package]', 'name = "sel5d13-mutations"', 'version = "0.1.0"', 'edition = "2021"', 'rust-version = "1.95"', '', '[workspace]', '', '[lib]', 'name = "semio_s_artifact_puzzle_5d_mut_any_5"', 'path = "lib.rs"', '', '[dependencies]']
for n, s in real["dependencies"].items(): lines.append(fmt(n, resolve(n, s)))
lines += ['', '[features]']
for k, v in real["features"].items(): lines.append(f"{k} = [" + ", ".join(f'"{x}"' for x in v) + "]")
lines += ['', '[dev-dependencies]']
dev = dict(real.get("dev-dependencies", {}))
dev["semio-framework-value-clone-source-testing"] = {"path": os.path.normpath(os.path.join(root, "🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/📦️packages/🦀️rust"))}
for n, s in dev.items(): lines.append(fmt(n, resolve(n, s)))
tests = out + "/tests.rs" if listed else f"{RET}/🧪️tests/🦀️.rs"
lines += ['', '[[test]]', 'name = "retained-mutation"', 'required-features = ["testkit"]', f'path = "{tests}"', '']
lines += ['[[test]]', 'name = "selection"', 'required-features = ["testkit"]', f'path = "{out}/sel_tests.rs"', '']
open(out + "/Cargo.toml", "w").write("\n".join(lines))
mirror_dir = host + "/🪞️mirror"
mirror = open(mirror_dir + "/🦀️.rs").read()
def absolute(match):
    rel = match.group(1)
    if rel == ".": return match.group(0)
    return '#[path = "' + os.path.normpath(os.path.join(mirror_dir, rel)) + '"]'
mirror = re.sub(r'#\[path = "([^"]*)"\]', absolute, mirror)
anchor = "pub use component::*;"
i = mirror.index("pub mod mutations {")
j = mirror.index(anchor, i)
mount = f'\n#[path = "{RET}/🦀️.rs"]\nmod retained;\npub use retained::Puzzle5dMutationPreparation;'
if listed:
    mount = mount.replace(RET + "/🦀️.rs", out + "/engine.rs")
dl = "pub use semio_s_artifact_puzzle_5d_diff::standards::v1::subsets::any::schema::diff;"
assert mirror.count(dl) >= 1
mirror = mirror.replace(dl, dl + "\n                    pub use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs;", 1)
i = mirror.index("pub mod mutations {")
j = mirror.index(anchor, i)
mirror = mirror[:j + len(anchor)] + mount + mirror[j + len(anchor):]
if listed:
    eng = open(RET + "/🦀️.rs").read()
    def put(old, new, count=1):
        global eng
        assert eng.count(old) == count, (old, eng.count(old))
        eng = eng.replace(old, new)
    def after_header(name, insert):
        global eng
        import re as _re
        found = list(_re.finditer(r"    fn " + name + r"[^\n]*\{\n", eng))
        assert len(found) == 1, name
        end = found[0].end()
        eng = eng[:end] + "        " + insert + "\n" + eng[end:]
    is_listed = "listed::Leaf::of(m.get()).is_some()"
    put('#[path="🧱️leaves/🦀️.rs"]\nmod leaves;', '#[path="' + RET + '/🧱️leaves/🦀️.rs"]\nmod leaves;\n#[path="' + RET + '/🪜️listed/🦀️.rs"]\nmod listed;')
    put("rvol:RetainedFieldPreparation<Puzzle5dTargetVolume>,", "rvol:RetainedFieldPreparation<Puzzle5dTargetVolume>,\n    x:listed::Slots,")
    put("rvol:Default::default()", "rvol:Default::default(),x:Default::default()")
    put("RetainedFieldPreparation::<Puzzle5dTargetVolume>::embedded_birth_work()?,", "RetainedFieldPreparation::<Puzzle5dTargetVolume>::embedded_birth_work()?,\n            Self::x_birth_work()?,")
    after_header("decision_demand", "if " + is_listed + "{if self.closing||self.decision_done{return Err(invalid())}return self.x_decision_demand(m,_b,body,max)}")
    after_header("decision_work_demand", "if " + is_listed + "{return self.x_decision_work_demand(m,b,body,max)}")
    after_header("decide_reply", "if " + is_listed + "{return self.x_decide_reply(m,b,body,max,effect,reply,recover)}")
    after_header("inverse_demand", "if " + is_listed + "{if self.closing||self.inverse_done{return Err(invalid())}return self.x_inverse_demand(m,b,_d,body,max)}")
    after_header("inverse_work_demand", "if " + is_listed + "{return self.x_inverse_work_demand(m,b,diff,body,max)}")
    after_header("inverse_reply", "if " + is_listed + "{return self.x_inverse_reply(m,b,diff,body,max,effect,reply,recover)}")
    put("fn begin_close(&mut self){self.closing=true;self.diagnostic.begin_close();}", "fn begin_close(&mut self){self.closing=true;self.diagnostic.begin_close();self.x_begin_close();}")
    line = "        if !self.diagnostic.terminal_is_empty(){return self.diagnostic."
    mq = "        if self.messages.is_some(){return Ok(fixed(size_of::<MutationMessageLedgerRetirement>()+2*size_of::<Vec<MutationMessage>>()))}\n"
    put(mq, mq + "        if let Some(q)=self.x_close_quote(body){return q.map(|(d,_)|d)}\n")
    mw = "        if self.messages.is_some(){return Ok(1)}\n"
    put(mw, mw + "        if let Some(q)=self.x_close_quote(body){return q.map(|(_,w)|w)}\n")
    ml = "        if self.ledger.is_some()||self.messages.is_some(){return false}\n"
    put(line + "requires_original_birth()}\n" + ml, line + "requires_original_birth()}\n" + ml + "        if let Some(r)=self.x_requires_original_birth(){return r}\n")
    put(line + "requires_original_control()}\n" + ml, line + "requires_original_control()}\n" + ml + "        if let Some(r)=self.x_requires_original_control(){return r}\n")
    put(line + "close_original_birth_step(original,grant)}\n", line + "close_original_birth_step(original,grant)}\n        if let Some(r)=self.x_close_original_birth_step(original,grant){return r}\n")
    put("}else if !self.did.terminal_is_empty(){", "}else if let Some(step)=self.x_close_step(original.as_deref_mut(),body,effect,recover,&mut work){step?\n            }else if !self.did.terminal_is_empty(){")
    put("self.closing&&self.diagnostic.terminal_is_empty()", "self.closing&&self.x_terminal_is_empty()&&self.diagnostic.terminal_is_empty()")
    open(out + "/engine.rs", "w").write(eng)
open(out + "/mirror.rs", "w").write(mirror)
lib = open(host + "/🦀️.rs").read().replace('#[path = "🪞️mirror/🦀️.rs"]', '#[path = "mirror.rs"]')
open(out + "/lib.rs", "w").write(lib)

if listed:
    src = open(RET + "/🧪️tests/🦀️.rs").read()
    assert src.count('include_str!("🔣️.json")') == 1
    open(out + "/tests.rs", "w").write(src.replace('include_str!("🔣️.json")', 'include_str!("cases.json")'))
    import subprocess
    subprocess.run(["python3", "-I", RET + "/gen5d_listed.py", out + "/cases.json", "listed"], check=True)

import shutil
shutil.copy(RET + "/selection-cases.json", out + "/selection-cases.json")
sel = open(RET + "/🧪️tests/🦀️.rs").read()
sel = sel.replace('include_str!("🔣️.json")', 'include_str!("selection-cases.json")')
open(out + "/sel_tests.rs", "w").write(sel)

sel = sel[:sel.index("const CATALOGUE:usize=41;")]
sel = sel.replace('fn catalogue()->Vec<serde_json::Value>{corpus()["catalogue"].as_array().unwrap().clone()}\n', '')
old = 'fn mutation(case:&serde_json::Value)->Puzzle5dMutation{serde_json::from_value(case["mutation"].clone()).unwrap_or_else(|e|panic!("{}: the fixture row is not a mutation: {e}",case["id"]))}'
assert old in sel
sel = sel.replace(old, 'fn mutation(case:&serde_json::Value)->Puzzle5dMutation{\n    let mut m:Puzzle5dMutation=serde_json::from_value(case["mutation"].clone()).unwrap_or_else(|e|panic!("{}: the fixture row is not a mutation: {e}",case["id"]));\n    if case["nan"].as_bool()==Some(true){match &mut m{Puzzle5dMutation::DragSelection2d(r)=>r.dx=f64::NAN,Puzzle5dMutation::DragSelection3d(r)=>r.offset[0]=f64::NAN,Puzzle5dMutation::RotateSelection3d(r)=>r.angle=f64::NAN,Puzzle5dMutation::ScaleSelection3d(r)=>r.factors[0]=f64::NAN,_=>{}}}\n    m\n}')
old2 = 'fn post_matches(post:&Puzzle5dSnapshot,expected:&serde_json::Value){'
assert old2 in sel
open(out + "/sel_tests.rs", "w").write(sel)

T = "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated"
toml = open(out + "/Cargo.toml").read()
toml = toml.replace("[dependencies]\n", '[dependencies]\nsemio-framework-replication-retained-selection-index = { path = "/home/deck/semio/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔎️selection-index/📦️packages/🦀️rust" }\n', 1)
open(out + "/Cargo.toml", "w").write(toml)
shutil.copy(T + "/m5d12-pkgx/Cargo.lock", out + "/Cargo.lock")
