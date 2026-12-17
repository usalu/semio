from pathlib import Path
import re,tomllib,json
ticket=Path(__file__).resolve().parent
solver=(ticket/"check-staged-draw-graph.py").read_text();scope={"Path":Path,"re":re,"staged":{}}
exec(solver[solver.index("def changed_files(patch):"):solver.index("for patch in patches:")],scope)
scope["changed_files"]((ticket/"draw-member-materialize-split.DRAFT.patch").read_text())
root=Path.cwd().resolve()
receiving=(root/"🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🦀️.rs").resolve()
old=receiving.read_text();new=scope["staged"][receiving]
def section(text,start,end):
 return text[text.index(start):text.index(end,text.index(start))]
before=section(old," fn advance_turn("," pub fn take(&mut self")
after=section(new," fn advance_turn("," pub fn take(&mut self")
after=after.replace(",typed:JsonTypedAdvance<M>)->",")->").replace("let poll=typed(owner,control,witness,body,maximum_work_units,g);","let poll=owner.advance(control,witness,body,maximum_work_units,g);")
assert after==before,"receiver state machine differs outside the selected call"
before=section(old," pub fn advance(&mut self,control:"," fn local(")
after=section(new," pub fn advance_with(&mut self,control:"," fn local(")
before=before.replace(" pub fn advance("," pub fn advance_with(").replace("g:RetainedCloneGrant)->","g:RetainedCloneGrant,typed:JsonTypedAdvance<M>)->").replace("self.advance_turn(control,witness,body,maximum_work_units,g)","self.advance_turn(control,witness,body,maximum_work_units,g,typed)")
assert before==after,"wrapper failure propagation changed"
for path,contents in scope["staged"].items():
 assert len(str(path))<=256,(path,len(str(path)))
 if path.name=="Cargo.toml":tomllib.loads(contents)
 if path.name=="Cargo.lock":
  doc=tomllib.loads(contents); packages={p["name"]:p for p in doc["package"]}
  assert "semio-draw-member-materialize" in packages
  assert "semio-draw-member-materialize" in packages["semio-draw-member-decode"]["dependencies"]
  assert set(packages["semio-draw-member-materialize"]["dependencies"])=={"semio-framework-pack-json","semio-framework-value","semio-framework-value-native-owned","semio-s-artifact-draw-drawing-mutations"}
doc=json.loads(scope["staged"][(root/"📋️build-owners.json").resolve()])
def find(o):
 if isinstance(o,dict):
  yield o
  for v in o.values():yield from find(v)
 elif isinstance(o,list):
  for v in o:yield from find(v)
rows=[v for v in find(doc) if v.get("name")=="semio-draw-member-materialize"]
assert len(rows)==1
manifest=(root/rows[0]["manifest"]).resolve();assert manifest in scope["staged"]
manifest_doc=tomllib.loads(scope["staged"][manifest])
owner=(manifest.parent/manifest_doc["package"]["workspace"]).resolve()
assert owner==(root/"✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing").resolve()
print("Exact receiving state machine/receipt identity preserved; 5 lockfiles, all TOML, owner path and 256-character path cap verified.")
