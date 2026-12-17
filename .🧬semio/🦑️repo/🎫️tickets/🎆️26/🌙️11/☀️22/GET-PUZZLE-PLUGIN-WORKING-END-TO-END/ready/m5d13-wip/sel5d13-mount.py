p='🪜️listed/🦀️.rs'
s=open(p,encoding='utf8').read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n,(a,s.count(a))
    s=s.replace(a,b)
rep('#[path="🔀️spliced/🦀️.rs"]\nmod spliced;','#[path="🔀️spliced/🦀️.rs"]\nmod spliced;\n#[path="../✋️selection/🦀️.rs"]\npub(crate) mod selection;')
rep("Leaf{Add,Replace,Remove,Delete,Catalogs,Splice,Batch}","Leaf{Add,Replace,Remove,Delete,Catalogs,Splice,Batch,Select}")
rep("M::SpliceSceneRowBatch(_)=>Some(Self::Batch),_=>None}}","M::SpliceSceneRowBatch(_)=>Some(Self::Batch),M::DragSelection2d(_)|M::DragSelection3d(_)|M::RotateSelection3d(_)|M::ScaleSelection3d(_)=>Some(Self::Select),_=>None}}")
rep("    pub(super) fn splices(self)->bool{matches!(self,Self::Splice|Self::Batch)}","    pub(super) fn splices(self)->bool{matches!(self,Self::Splice|Self::Batch)}\n    pub(super) fn selects(self)->bool{self==Self::Select}")
rep("Leaf::Splice|Leaf::Batch=>true}}","Leaf::Splice|Leaf::Batch|Leaf::Select=>true}}")
rep("    d2:RetainedDiagnosticPreparation<2>,\n","    d2:RetainedDiagnosticPreparation<2>,\n    sel:selection::SelSlots,\n")
rep("d2:Default::default(),","d2:Default::default(),sel:Default::default(),")
for pre,post in [("let (_,w)=self.s_decision_quote(m,b,body,max)?;return Ok(if w>0&&w<=max{w}else{0})","let (_,w)=self.sel_decision_quote(m,b,body,max)?;return Ok(if w>0&&w<=max{w}else{0})"),
 ("return self.s_decision_quote(m,b,body,max).map(|(d,_)|d)","return self.sel_decision_quote(m,b,body,max).map(|(d,_)|d)"),
 ("return self.s_decision_reply(m,b,body,max,effect,reply,recover)","return self.sel_decision_reply(m,b,body,max,effect,reply,recover)"),
 ("return self.s_inverse_quote(m,b,d,body,max).map(|(q,_)|q)","return self.sel_inverse_quote(m,b,d,body,max).map(|(q,_)|q)"),
 ("let (_,w)=self.s_inverse_quote(m,b,d,body,max)?;return Ok(if w>0&&w<=max{w}else{0})","let (_,w)=self.sel_inverse_quote(m,b,d,body,max)?;return Ok(if w>0&&w<=max{w}else{0})"),
 ("return self.s_inverse_reply(m,b,diff,body,max,effect,reply,recover)","return self.sel_inverse_reply(m,b,diff,body,max,effect,reply,recover)")]:
    old="        if Leaf::of(m.get()).is_some_and(Leaf::splices){"+pre+"}"
    rep(old,"        if Leaf::of(m.get()).is_some_and(Leaf::selects){"+post+"}\n"+old)
rep("Leaf::Catalogs|Leaf::Splice|Leaf::Batch=>M::ReplaceKindCatalogs","Leaf::Catalogs|Leaf::Splice|Leaf::Batch|Leaf::Select=>M::ReplaceKindCatalogs")
rep("self.x.s.begin_close();","self.x.s.begin_close();self.x.sel.begin_close();")
rep("&&self.x.s.terminal_is_empty()\n","&&self.x.s.terminal_is_empty()&&self.x.sel.terminal_is_empty()\n")
rep("        self.x.s.close_quote(body)\n","        if let Some(q)=self.x.sel.close_quote(body){return Some(q)}\n        self.x.s.close_quote(body)\n")
rep("        self.x.s.requires_original_birth()\n","        if let Some(q)=self.x.sel.requires_original_birth(){return Some(q)}\n        self.x.s.requires_original_birth()\n")
rep("        self.x.s.requires_original_control()\n","        if let Some(q)=self.x.sel.requires_original_control(){return Some(q)}\n        self.x.s.requires_original_control()\n")
rep("        self.x.s.close_step(&mut self.flight,original,body,effect,recover,work)\n","        if !self.x.sel.terminal_is_empty(){return self.x.sel.close_step(&mut self.flight,original,body,effect,recover,work)}\n        self.x.s.close_step(&mut self.flight,original,body,effect,recover,work)\n")
rep("        self.x.s.close_original_birth_step(original,grant)\n","        if !self.x.sel.terminal_is_empty(){return self.x.sel.close_original_birth_step(original,grant)}\n        self.x.s.close_original_birth_step(original,grant)\n")
s+='''
impl selection::Selecting for M{
    fn selection(&self)->Option<selection::Cmd<'_>>{
        use selection::{Cmd,Kind};
        Some(match self{
            M::DragSelection2d(r)=>Cmd{kind:Kind::Drag2d,targets:&r.targets,v:[r.dx,r.dy,0.0],angle:0.0},
            M::DragSelection3d(r)=>Cmd{kind:Kind::Drag3d,targets:&r.targets,v:r.offset,angle:0.0},
            M::RotateSelection3d(r)=>Cmd{kind:Kind::Rotate3d,targets:&r.targets,v:r.axis,angle:r.angle},
            M::ScaleSelection3d(r)=>Cmd{kind:Kind::Scale3d,targets:&r.targets,v:r.factors,angle:0.0},
            _=>return None,
        })
    }
    fn selection_row(id:Text,row:selection::Inv)->Self{
        use selection::Inv as I;
        match row{
            I::Move2d(x,y)=>mu::move_part_2d(id,x,y),I::Move3d(o)=>mu::move_part_3d(id,o),I::MoveVolume(o)=>mu::move_target_volume(id,o),
            I::Rotate3d(q)=>mu::rotate_part_3d(id,q),I::RotateVolume(q)=>mu::rotate_target_volume(id,q),
            I::Scale3d(c)=>mu::scale_part_3d(id,c),I::ScaleVolume(c)=>mu::scale_target_volume(id,c),
        }
    }
}
'''
open(p,'w',encoding='utf8').write(s)
