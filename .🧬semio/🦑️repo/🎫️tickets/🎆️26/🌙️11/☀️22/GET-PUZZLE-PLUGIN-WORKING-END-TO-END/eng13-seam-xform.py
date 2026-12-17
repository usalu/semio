#!/usr/bin/env python3
"""Splits the Puzzle5d retained engine (core, listed, spliced) from its variant table: usage xform.py <frozen-or-live retained dir> <out engine dir>."""
import re, sys, pathlib
src = pathlib.Path(sys.argv[1]); out = pathlib.Path(sys.argv[2])
core = (src/"🦀️.rs").read_text(); core = re.sub(r'#\[path="[^"]*🧱️leaves/🦀️.rs"\]\nmod leaves;\n#\[path="[^"]*🪜️listed/🦀️.rs"\]\nmod listed;\n', '#[path="🧱️leaves/🦀️.rs"]\nmod leaves;\n', core); listed = (src/"🪜️listed/🦀️.rs").read_text(); spl = (src/"🪜️listed/🔀️spliced/🦀️.rs").read_text()

def sub(text, old, new, count=1):
    assert text.count(old) >= 1, "missing: " + old[:90]
    return text.replace(old, new) if count == 0 else text.replace(old, new, count)

def rx(text, pat, new, minimum=1):
    out_text, n = re.subn(pat, new, text, flags=re.S if "\\n.*?" in pat else 0)
    assert n >= minimum, "regex missing: " + pat
    return out_text

def generics(t):
    for name in ("KeySpec", "TextSpec", "StrSpec", "InvB", "InsSpec", "Spec"):
        t = rx(t, r"(?<![A-Za-z_])" + name + r"(?![A-Za-z_<{(:])", name + "<M>", 0)
        t = t.replace("struct " + name + "<M>{", "struct " + name + "<M>{")
    t = rx(t, r"RowSpec<(Puzzle5d[A-Za-z]+|R)>", r"RowSpec<M,\1>", 0)
    t = rx(t, r"InvRow<(Puzzle5d[A-Za-z]+|R)>", r"InvRow<M,\1>", 0)
    return t

core = sub(core, "use crate::standards::v1::subsets::any::schema::mutations::Puzzle5dMutation;\n", "")
core = sub(core, "pub(crate) type M=Puzzle5dMutation;\n", "")
core = sub(core, '#[path="🧱️leaves/🦀️.rs"]\nmod leaves;\n', '#[path="🪜️listed/🦀️.rs"]\nmod listed;\n#[path="seam.rs"]\nmod seam;\npub use seam::{Puzzle5dRetained,Scope,Shape};\npub use listed::Leaf;\n')
core = sub(core, "impl RetainedMutation<S> for M{type Preparation=Puzzle5dMutationPreparation;}\n\n", "")
core = sub(core, "leaves::spec(m)", "M::spec(m)")
core = core.replace("pub(crate)", "pub")
for old in ("pub struct KeySpec{", "pub struct TextSpec{", "pub struct StrSpec{", "pub struct InvB{", "pub struct InsSpec{", "pub struct Spec{"):
    core = sub(core, old, old[:-1] + "<M>{")
core = sub(core, "pub struct RowSpec<R>{", "pub struct RowSpec<M,R>{")
core = sub(core, "pub struct InvRow<R>{", "pub struct InvRow<M,R>{")
core = sub(core, "pub struct Puzzle5dMutationPreparation{", "pub struct Puzzle5dMutationPreparation<M:Puzzle5dRetained>{")
core = sub(core, "impl Puzzle5dMutationPreparation{", "impl<M:Puzzle5dRetained> Puzzle5dMutationPreparation<M>{")
core = sub(core, "impl RetainedMutationPreparation<S,M> for Puzzle5dMutationPreparation{", "impl<M:Puzzle5dRetained> RetainedMutationPreparation<S,M> for Puzzle5dMutationPreparation<M>{")
core = sub(core, "impl Drop for Puzzle5dMutationPreparation{", "impl<M:Puzzle5dRetained> Drop for Puzzle5dMutationPreparation<M>{")
core = generics(core)
core = sub(core, "fn mutation_head()->usize{size_of::<M>()}", "fn mutation_head<M>()->usize{size_of::<M>()}")
core = core.replace("mutation_head()", "mutation_head::<M>()")
core = core.replace("fn mutation_head::<M>()", "fn mutation_head<M>()")
core = sub(core, '#[path="🧱️leaves/🦀️.rs"]\nmod leaves;\n', '#[path="🪜️listed/🦀️.rs"]\nmod listed;\n#[path="seam.rs"]\nmod seam;\npub use seam::{Puzzle5dRetained,Scope,Shape};\npub use listed::Leaf;\n') if False else core
(out/"🪜️listed/🔀️spliced").mkdir(parents=True, exist_ok=True)

listed = sub(listed, "pub(super) enum Leaf{", "pub enum Leaf{")
listed = sub(listed, "    pub(super) fn of(m:&M)->Option<Self>{match m{M::AddPartGrip(_)=>Some(Self::Add),M::ReplacePartGrip(_)=>Some(Self::Replace),M::RemovePartGrip(_)=>Some(Self::Remove),M::DeletePart(_)=>Some(Self::Delete),M::ReplaceKindCatalogs(_)=>Some(Self::Catalogs),M::SpliceSceneRows(_)=>Some(Self::Splice),M::SpliceSceneRowBatch(_)=>Some(Self::Batch),_=>None}}\n", "")
listed = rx(listed, r"Leaf::of\(", "M::listed_leaf(", 1)
for name, ret in (("part_id", "Text"), ("grip_id", "Text"), ("new_kind", "OptText"), ("new_2d_kind", "OptText"), ("new_label", "OptText"), ("new_catalogs", "Option<Puzzle5dKindCatalogs>"), ("grip_row", "Puzzle5dGrip")):
    listed = rx(listed, r"fn " + name + r"<'a>\(m:Ref<'a,M>\)->Ref<'a,[A-Za-z0-9<>]+>\{.*\}\n", "fn " + name + "<'a,M:Puzzle5dRetained>(m:Ref<'a,M>)->Ref<'a," + ret + ">{M::" + name + "(m)}\n")
listed = rx(listed, r"fn conn\(f:Puzzle5dFastener,tag:usize\)->M\{.*\}\n", "fn conn<M:Puzzle5dRetained>(f:Puzzle5dFastener,tag:usize)->M{M::connect(f,tag)}\n")
for name, sig, body in (("put_tail_part_id", "v:Text", "Text"), ("put_tail_grip_id", "v:Text", "Text"), ("put_tail_grip", "v:Puzzle5dGrip", "Puzzle5dGrip"), ("put_tail_part", "v:Puzzle5dPart", "Puzzle5dPart")):
    listed = rx(listed, r"fn " + name + r"\(row:&mut M," + sig + r"\)->bool\{.*\}\n", "fn " + name + "<M:Puzzle5dRetained>(row:&mut M," + sig + ")->bool{M::" + name + "(row,v)}\n")
listed = sub(listed, """        match (leaf,m){
            (Leaf::Remove,M::RemovePartGrip(p))=>is_full(&f.source,&p.part_id,&p.grip_id)||is_full(&f.target,&p.part_id,&p.grip_id),
            (Leaf::Delete,M::DeletePart(p))=>b.parts.get(at).is_some_and(|part|part.grips.iter().any(|g|is_full(&f.source,&p.id,&g.id)||is_full(&f.target,&p.id,&g.id))),
            _=>{let _=gat;false}
        }""", """        match (leaf,M::removal_scope(m)){
            (Leaf::Remove,Some(Scope::Grip{part,grip}))=>is_full(&f.source,part,grip)||is_full(&f.target,part,grip),
            (Leaf::Delete,Some(Scope::Part{id}))=>b.parts.get(at).is_some_and(|part|part.grips.iter().any(|g|is_full(&f.source,id,&g.id)||is_full(&f.target,id,&g.id))),
            _=>{let _=gat;false}
        }""")
listed = rx(listed, r"        match leaf\{\n            Leaf::Add=>M::RemovePartGrip.*?\n            Leaf::Catalogs\|Leaf::Splice\|Leaf::Batch=>M::ReplaceKindCatalogs\(mu::replace_kind_catalogs::ReplaceKindCatalogs\{new_catalogs:None\}\),\n        \}", "        M::inverse_skeleton(leaf,at,gat)") if False else listed
m_ = re.search(r"        match leaf\{\n            Leaf::Add=>M::RemovePartGrip.*?Leaf::Catalogs\|Leaf::Splice\|Leaf::Batch=>M::ReplaceKindCatalogs\([^\n]*\n        \}", listed, re.S)
assert m_, "skeleton"
listed = listed[:m_.start()] + "        M::inverse_skeleton(leaf,at,gat)" + listed[m_.end():]
listed = rx(listed, r"rows\.push\(M::ReplaceKindCatalogs\(mu::replace_kind_catalogs::ReplaceKindCatalogs\{new_catalogs:(kind_catalogs_of\(&b\.get\(\)\.kind_catalogs,&b\.get\(\)\.kind_catalogs_extra[^}]*?)\}\)\);", r"rows.push(M::catalogs_row(\1));")
listed = sub(listed, "self.decision_phase=match m.get(){M::ReplacePartGrip(r) if r.new_grip.id!=r.grip_id=>self.x_refuse(Why::Invariant),_=>Self::x_first_scan(leaf)};", "self.decision_phase=if M::grip_id_changed(m.get()){self.x_refuse(Why::Invariant)}else{Self::x_first_scan(leaf)};")
listed = rx(listed, r"let key=match m\.get\(\)\{M::AddPartGrip\(r\)=>&r\.part_id,[^\n]*?_=>return Err\(unsupported\(\)\.into\(\)\)\};", "let key=match M::part_key(m.get()){Some(key)=>key,None=>return Err(unsupported().into())};")
listed = sub(listed, "match (leaf,m){\n            (Leaf::Add,M::AddPartGrip(p))=>{", "match (leaf,M::shape(m)){\n            (Leaf::Add,Some(Shape::Add{index}))=>{")
listed = sub(listed, "index:p.index.map_or(part.grips.len(),|i|i.min(part.grips.len()))", "index:index.map_or(part.grips.len(),|i|i.min(part.grips.len()))")
listed = sub(listed, "(Leaf::Replace,M::ReplacePartGrip(p))=>{", "(Leaf::Replace,Some(Shape::Replace{new_grip}))=>{")
listed = sub(listed, "grip_patch(&p.new_grip,grip)", "grip_patch(new_grip,grip)")
listed = sub(listed, "(Leaf::Remove,M::RemovePartGrip(_))=>{", "(Leaf::Remove,Some(Shape::Remove))=>{")
listed = sub(listed, "(Leaf::Delete,M::DeletePart(_))=>{", "(Leaf::Delete,Some(Shape::Delete))=>{")
listed = rx(listed, r"let key=match m\.get\(\)\{M::AddPartGrip\(r\)=>&r\.grip\.id,[^\n]*?_=>return Err\(unsupported\(\)\.into\(\)\)\};", "let key=match M::grip_key(m.get()){Some(key)=>key,None=>return Err(unsupported().into())};")
listed = sub(listed, "let (M::ReplacePartGrip(r),Some(at),Some(gat))=(m.get(),self.at,self.x.gat)else", "let (Some(Shape::Replace{new_grip:replacing}),Some(at),Some(gat))=(M::shape(m.get()),self.at,self.x.gat)else")
listed = sub(listed, "grip_patch(&r.new_grip,grip);\n                    self.x.flags=flags;", "grip_patch(replacing,grip);\n                    self.x.flags=flags;")
listed = sub(listed, "use crate::standards::v1::subsets::any::schema::mutations as mu;\n", "")
listed = sub(listed, "pub(super) struct Slots{", "pub(super) struct Slots<M:Puzzle5dRetained>{")
listed = sub(listed, "conns:Option<RetainedFieldList<Puzzle5dFastener,M>>", "conns:Option<RetainedFieldList<Puzzle5dFastener,M>>")
listed = sub(listed, "impl Default for Slots{", "impl<M:Puzzle5dRetained> Default for Slots<M>{")
listed = sub(listed, "impl Puzzle5dMutationPreparation{", "impl<M:Puzzle5dRetained> Puzzle5dMutationPreparation<M>{", 0)
listed = generics(listed)
listed = listed.replace("mutation_head()", "mutation_head::<M>()")
listed = listed.replace("x:Slots,", "x:Slots<M>,") if "x:Slots," in listed else listed

spl = sub(spl, "use mu::splice_scene_row_batch::{SpliceSceneRowBatch as Bat,SCENE_SPLICE_BATCH};", "use crate::standards::v1::subsets::any::schema::mutations::splice_scene_row_batch::{SpliceSceneRowBatch as Bat,SCENE_SPLICE_BATCH};")
spl = sub(spl, "use mu::splice_scene_rows::{SpliceSceneRows as Spl,SCENE_ROW_CHUNK};", "use crate::standards::v1::subsets::any::schema::mutations::splice_scene_rows::{SpliceSceneRows as Spl,SCENE_ROW_CHUNK};")
spl = rx(spl, r"fn spl_of\(m:&M,e:usize\)->Option<&Spl>\{.*\}\n", "fn spl_of<M:Puzzle5dRetained>(m:&M,e:usize)->Option<&Spl>{M::splice_edit(m,e)}\n")
spl = rx(spl, r"fn n_of\(m:&M\)->usize\{.*\}\n", "fn n_of<M:Puzzle5dRetained>(m:&M)->usize{M::splice_count(m)}\n")
spl = rx(spl, r"fn spl_ref<'a>\(m:Ref<'a,M>,e:usize\)->Ref<'a,Spl>\{\n.*?\n\}\n", "fn spl_ref<'a,M:Puzzle5dRetained>(m:Ref<'a,M>,e:usize)->Ref<'a,Spl>{M::splice_ref(m,e)}\n")
spl = spl.replace("matches!(m.get(),M::SpliceSceneRows(_))", "M::splice_single(m.get())")
spl = sub(spl, """        match self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?{
            M::SpliceSceneRows(p)=>Ok(p),
            M::SpliceSceneRowBatch(p)=>p.edits.get_mut(n-1-e).ok_or_else(invalid),
            _=>Err(invalid()),
        }""", """        let row=self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?;
        M::splice_out(row,n,e).ok_or_else(invalid)""")
spl = sub(spl, "rows.push(if single{M::SpliceSceneRows(Spl::default())}else{M::SpliceSceneRowBatch(Bat{edits:Vec::new()})});", "rows.push(M::splice_row(single));")
spl = sub(spl, "let M::SpliceSceneRowBatch(out)=self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?else{return Err(invalid().into())};\n                    out.edits=edits;", "let out=M::batch_edits(self.rows.as_mut().and_then(|r|r.first_mut()).ok_or_else(invalid)?).ok_or_else(invalid)?;\n                    *out=edits;")
spl = sub(spl, "impl Puzzle5dMutationPreparation{", "impl<M:Puzzle5dRetained> Puzzle5dMutationPreparation<M>{", 0)
spl = generics(spl)
def free_generics(text):
    out_lines = []; in_tab = False
    for ln in text.split("\n"):
        if re.match(r"(trait Tab|impl Tab for)", ln): in_tab = True
        elif ln.startswith("}"): in_tab = False
        m = re.match(r"^(\s*)((?:pub\(super\) )?fn )(\w+)(<[^>(]*>)?\(([^{;]*)", ln)
        if m and (m.group(1) == "" or (in_tab and m.group(1) == "    ")) and re.search(r"\bM\b", m.group(5).split("->")[0]) and "Puzzle5dRetained" not in ln.split("(")[0]:
            gen = m.group(4)
            gen = "<M:Puzzle5dRetained>" if not gen else gen[:-1] + ",M:Puzzle5dRetained>"
            ln = ln[:m.start(4) if m.group(4) else m.end(3)] + gen + ln[m.end(4) if m.group(4) else m.end(3):]
        out_lines.append(ln)
    return "\n".join(out_lines)
spl = free_generics(spl)
spl = spl.replace("mutation_head()", "mutation_head::<M>()")
spl = re.sub(r"\b(row_at|src)::<(\w+)>", r"\1::<\2,_>", spl)
core = re.sub(r"listed::Leaf::of\(", "M::listed_leaf(", core)
core = core.replace("x:listed::Slots,", "x:listed::Slots<M>,")
listed = free_generics(listed)

(out/"core.rs").write_text(core); (out/"🪜️listed/🦀️.rs").write_text(listed); (out/"🪜️listed/🔀️spliced/🦀️.rs").write_text(spl)
print("ok", len(core), len(listed), len(spl))
