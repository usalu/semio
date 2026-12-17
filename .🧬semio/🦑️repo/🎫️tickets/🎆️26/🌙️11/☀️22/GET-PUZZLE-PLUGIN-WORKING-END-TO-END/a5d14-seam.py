#!/usr/bin/env python3
"""Generates the generic Puzzle5d retained engine (core, listed, spliced, selection, seam) and the variant table from the m5d13 wip: usage a5d14-seam.py <wip dir> <out dir>. Out: engine/ and variants/."""
import re, sys, pathlib, runpy, types
here = pathlib.Path(__file__).resolve().parent
wip = pathlib.Path(sys.argv[1]); out = pathlib.Path(sys.argv[2])
eng = out / "engine"; eng.mkdir(parents=True, exist_ok=True)
src = (here / "eng13-seam-xform.py").read_text()
head = src[:src.index('(out/"core.rs").write_text')]
g = {"__name__": "xform", "__file__": str(here / "eng13-seam-xform.py")}
sys.argv = ["xform", str(wip), str(eng)]
exec(compile(head, "xform", "exec"), g)
core, listed, spl, sub, rx, generics, free_generics = g["core"], g["listed"], g["spl"], g["sub"], g["rx"], g["generics"], g["free_generics"]
sel = (wip / "✋️selection/🦀️.rs").read_text()

def rep(text, a, b, n=1):
    assert text.count(a) == n, (a, text.count(a))
    return text.replace(a, b)

listed = rep(listed, '#[path="🔀️spliced/🦀️.rs"]\nmod spliced;', '#[path="🔀️spliced/🦀️.rs"]\nmod spliced;\n#[path="../✋️selection/🦀️.rs"]\npub(crate) mod selection;\npub use selection::{Cmd,Inv,Kind,Selecting};')
listed = rep(listed, "Leaf{Add,Replace,Remove,Delete,Catalogs,Splice,Batch}", "Leaf{Add,Replace,Remove,Delete,Catalogs,Splice,Batch,Select}")
listed = rep(listed, "    pub(super) fn splices(self)->bool{matches!(self,Self::Splice|Self::Batch)}", "    pub(super) fn splices(self)->bool{matches!(self,Self::Splice|Self::Batch)}\n    pub(super) fn selects(self)->bool{self==Self::Select}")
listed = rep(listed, "Leaf::Splice|Leaf::Batch=>true}}", "Leaf::Splice|Leaf::Batch|Leaf::Select=>true}}")
listed = rep(listed, "    d2:RetainedDiagnosticPreparation<2>,\n", "    d2:RetainedDiagnosticPreparation<2>,\n    sel:selection::SelSlots,\n")
listed = rep(listed, "d2:Default::default(),", "d2:Default::default(),sel:Default::default(),")
for pre, post in [("let (_,w)=self.s_decision_quote(m,b,body,max)?;return Ok(if w>0&&w<=max{w}else{0})", "let (_,w)=self.sel_decision_quote(m,b,body,max)?;return Ok(if w>0&&w<=max{w}else{0})"),
 ("return self.s_decision_quote(m,b,body,max).map(|(d,_)|d)", "return self.sel_decision_quote(m,b,body,max).map(|(d,_)|d)"),
 ("return self.s_decision_reply(m,b,body,max,effect,reply,recover)", "return self.sel_decision_reply(m,b,body,max,effect,reply,recover)"),
 ("return self.s_inverse_quote(m,b,d,body,max).map(|(q,_)|q)", "return self.sel_inverse_quote(m,b,d,body,max).map(|(q,_)|q)"),
 ("let (_,w)=self.s_inverse_quote(m,b,d,body,max)?;return Ok(if w>0&&w<=max{w}else{0})", "let (_,w)=self.sel_inverse_quote(m,b,d,body,max)?;return Ok(if w>0&&w<=max{w}else{0})"),
 ("return self.s_inverse_reply(m,b,diff,body,max,effect,reply,recover)", "return self.sel_inverse_reply(m,b,diff,body,max,effect,reply,recover)")]:
    old = "        if M::listed_leaf(m.get()).is_some_and(Leaf::splices){" + pre + "}"
    listed = rep(listed, old, "        if M::listed_leaf(m.get()).is_some_and(Leaf::selects){" + post + "}\n" + old)
listed = rep(listed, "self.x.s.begin_close();", "self.x.s.begin_close();self.x.sel.begin_close();")
listed = rep(listed, "&&self.x.s.terminal_is_empty()\n", "&&self.x.s.terminal_is_empty()&&self.x.sel.terminal_is_empty()\n")
listed = rep(listed, "        self.x.s.close_quote(body)\n", "        if let Some(q)=self.x.sel.close_quote(body){return Some(q)}\n        self.x.s.close_quote(body)\n")
listed = rep(listed, "        self.x.s.requires_original_birth()\n", "        if let Some(q)=self.x.sel.requires_original_birth(){return Some(q)}\n        self.x.s.requires_original_birth()\n")
listed = rep(listed, "        self.x.s.requires_original_control()\n", "        if let Some(q)=self.x.sel.requires_original_control(){return Some(q)}\n        self.x.s.requires_original_control()\n")
listed = rep(listed, "        self.x.s.close_step(&mut self.flight,original,body,effect,recover,work)\n", "        if !self.x.sel.terminal_is_empty(){return self.x.sel.close_step(&mut self.flight,original,body,effect,recover,work)}\n        self.x.s.close_step(&mut self.flight,original,body,effect,recover,work)\n")
listed = rep(listed, "        self.x.s.close_original_birth_step(original,grant)\n", "        if !self.x.sel.terminal_is_empty(){return self.x.sel.close_original_birth_step(original,grant)}\n        self.x.s.close_original_birth_step(original,grant)\n")

mu_use = "use crate::standards::v1::subsets::any::schema::mutations::support::{PUZZLE5D_FLAT_TO_WORLD as FLAT,puzzle5d_scaled as scaled};\nuse semio_s_artifact_puzzle_3d_model::{quat_from_axis_angle,quat_mul};"
sel = rep(sel, "use mu::{PUZZLE5D_FLAT_TO_WORLD as FLAT,puzzle5d_scaled as scaled,quat_from_axis_angle,quat_mul};", mu_use)
sel = rep(sel, "    pub fn put_inverse(&mut self,rows:&mut Vec<M>,c:&Cmd,b:&S,id:Text)->bool{", "    pub fn put_inverse<M:Puzzle5dRetained>(&mut self,rows:&mut Vec<M>,c:&Cmd,b:&S,id:Text)->bool{")
sel = rep(sel, "impl Puzzle5dMutationPreparation{", "impl<M:Puzzle5dRetained> Puzzle5dMutationPreparation<M>{")
sel = generics(sel)
sel = free_generics(sel)
sel = sel.replace("size_of::<M>()", "size_of::<M>()").replace("mutation_head()", "mutation_head::<M>()")
sel = sel.replace("pub(super) fn sel_", "pub(super) fn sel_")

core = rep(core, "pub use listed::Leaf;", "pub use listed::{Cmd,Inv,Kind,Leaf,Selecting};")
seam = (here / "🗑️generated/eng13-seam/engine/seam.rs").read_text()
seam = rep(seam, "+Send+Sync+'static{", "+Send+Sync+'static+super::listed::Selecting{")
(eng / "seam.rs").write_text(seam)
(eng / "🪜️listed").mkdir(parents=True, exist_ok=True)
(eng / "✋️selection").mkdir(parents=True, exist_ok=True)
(eng / "core.rs").write_text(core); (eng / "🪜️listed/🦀️.rs").write_text(listed); (eng / "🪜️listed/🔀️spliced/🦀️.rs").write_text(spl); (eng / "✋️selection/🦀️.rs").write_text(sel)
print("ok", len(core), len(listed), len(spl), len(sel))
