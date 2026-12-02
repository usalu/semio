//! 🌿 Owner-bound numeric AST arena built from the production expression tree.
use super::Expr;
use super::numeric::{NumericInstruction, NumericValue};

#[derive(Clone, Copy, Debug)]
pub(super) enum ArenaNode { Number(f64), Boolean(bool), Neg(Option<usize>), Percent(Option<usize>), Binary(char,Option<usize>,Option<usize>) }
#[derive(Clone, Copy)]
enum Edge { Unary, Left, Right }
pub(super) struct Pending { expr: Box<Expr>, parent: usize, edge: Edge }
/// 📦 An unsupported subtree transferred intact to general Expr retirement.
pub(super) enum UnsupportedOwner { Root(Expr), Boxed(Box<Expr>) }

/// 🚦 Allocation is external; released bytes account for one consumed expression box.
#[derive(Debug,PartialEq,Eq)]
pub(super) enum ArenaStatus { Progress, NeedArena(usize), NeedPending(usize), NeedRelease(usize), Unsupported, Complete }

/// 🧷 Holds the root until moved into a caller-owned arena; remaining boxes remain caller-owned.
pub(super) struct ArenaBuilder { root: Option<Expr>, started: bool, closing: bool, sealed: bool, failed: bool }

impl ArenaBuilder {
    pub fn new(root: Expr)->Self { Self { root:Some(root),started:false,closing:false,sealed:false,failed:false } }
    fn current<'a>(&'a self, pending: &'a [Pending])->Option<(&'a Expr,bool)> {
        if !self.started { self.root.as_ref().map(|root|(root,true)) } else { pending.last().map(|entry|(entry.expr.as_ref(),false)) }
    }
    fn children(expr:&Expr)->Option<usize> { match expr { Expr::Num(_) | Expr::Bool(_)=>Some(0), Expr::Neg(_) | Expr::Percent(_)=>Some(1), Expr::Binary(op,_,_) if matches!(op,'+'|'-'|'*'|'/'|'^')=>Some(2), _=>None } }
    /// ⏭ Moves one node and consumes at most one admitted Box allocation.
    pub fn advance(&mut self, arena:&mut Vec<ArenaNode>, pending:&mut Vec<Pending>, fuel:usize, release:usize)->Result<(usize,usize,ArenaStatus),&'static str> {
        use ArenaStatus as S;
        if self.closing || self.sealed {return Err("numeric arena is closed");}
        if fuel==0 {return Ok((0,0,S::Progress));}
        let Some((current,is_root))=self.current(pending) else {return Ok((0,0,S::Complete))};
        let Some(count)=Self::children(current) else {self.failed=true;return Ok((1,0,S::Unsupported))};
        let arena_need=arena.len().checked_add(1).ok_or("arena capacity overflow")?;
        if arena.capacity()<arena_need {return Ok((0,0,S::NeedArena(arena_need)));}
        let pending_need=pending.len().checked_sub(usize::from(!is_root)).and_then(|n|n.checked_add(count)).ok_or("pending capacity overflow")?;
        if pending.capacity()<pending_need {return Ok((0,0,S::NeedPending(pending_need)));}
        let bytes=if is_root {0} else {std::mem::size_of::<Expr>()};
        if release<bytes {return Ok((0,0,S::NeedRelease(bytes)));}
        let (expr,parent)=if is_root {self.started=true;(self.root.take().ok_or("numeric root missing")?,None)} else {let item=pending.pop().ok_or("numeric pending missing")?;(*item.expr,Some((item.parent,item.edge)))};
        let index=arena.len();
        let node=match expr {
            Expr::Num(n)=>ArenaNode::Number(n), Expr::Bool(b)=>ArenaNode::Boolean(b),
            Expr::Neg(child)=>{pending.push(Pending{expr:child,parent:index,edge:Edge::Unary});ArenaNode::Neg(None)},
            Expr::Percent(child)=>{pending.push(Pending{expr:child,parent:index,edge:Edge::Unary});ArenaNode::Percent(None)},
            Expr::Binary(op,left,right)=>{pending.push(Pending{expr:right,parent:index,edge:Edge::Right});pending.push(Pending{expr:left,parent:index,edge:Edge::Left});ArenaNode::Binary(op,None,None)},
            _=>return Err("numeric expression changed"),
        };
        arena.push(node);
        if let Some((parent,edge))=parent {
            match (arena.get_mut(parent).ok_or("numeric parent missing")?,edge) {
                (ArenaNode::Neg(child)|ArenaNode::Percent(child),Edge::Unary)=>*child=Some(index),
                (ArenaNode::Binary(_,left,_),Edge::Left)=>*left=Some(index),
                (ArenaNode::Binary(_,_,right),Edge::Right)=>*right=Some(index),
                _=>return Err("numeric parent changed"),
            }
        }
        Ok((1,bytes,S::Progress))
    }
    /// 🔒 Moves a complete arena into a uniquely identified immutable owner.
    pub fn seal(&mut self,arena:&mut Vec<ArenaNode>,pending:&[Pending])->Result<ArenaOwner,&'static str> {
        if self.closing || self.sealed || self.failed || !self.started || self.root.is_some() || !pending.is_empty() || arena.is_empty() {return Err("numeric arena is incomplete");}
        let id=NEXT_OWNER.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|value|value.checked_add(1)).map_err(|_|"numeric owner identity exhausted")?;
        self.sealed=true; Ok(ArenaOwner{id,nodes:std::mem::take(arena),closing:false})
    }
    /// ♻️ Transfers an unsupported subtree intact to separately funded general Expr retirement.
    pub fn detach_unsupported(&mut self,pending:&mut Vec<Pending>)->Option<UnsupportedOwner> {
        let (current,is_root)=self.current(pending)?; if Self::children(current).is_some(){return None;}
        if is_root {self.started=true;self.root.take().map(UnsupportedOwner::Root)} else {pending.pop().map(|item|UnsupportedOwner::Boxed(item.expr))}
    }
    /// ♻️ Retires one arena slot or expands one remaining numeric expression per turn.
    pub fn close(&mut self, arena:&mut Vec<ArenaNode>, pending:&mut Vec<Pending>, fuel:usize, release:usize)->Result<(usize,usize,ArenaStatus),&'static str> {
        use ArenaStatus as S;
        if self.sealed {return Err("numeric arena was sealed");}
        self.closing=true;
        if fuel==0 {return Ok((0,0,S::Progress));}
        if arena.pop().is_some() {return Ok((1,0,S::Progress));}
        let Some((current,is_root))=self.current(pending) else {return Ok((0,0,S::Complete))};
        let Some(count)=Self::children(current) else {self.failed=true;return Ok((1,0,S::Unsupported))};
        let need=pending.len().checked_sub(usize::from(!is_root)).and_then(|n|n.checked_add(count)).ok_or("pending capacity overflow")?;
        if pending.capacity()<need {return Ok((0,0,S::NeedPending(need)));}
        let bytes=if is_root {0} else {std::mem::size_of::<Expr>()};
        if release<bytes {return Ok((0,0,S::NeedRelease(bytes)));}
        let expr=if is_root {self.started=true;self.root.take().ok_or("numeric root missing")?} else {*pending.pop().ok_or("numeric pending missing")?.expr};
        match expr {
            Expr::Num(_) | Expr::Bool(_)=>{},
            Expr::Neg(child)|Expr::Percent(child)=>pending.push(Pending{expr:child,parent:0,edge:Edge::Unary}),
            Expr::Binary(_,left,right)=>{pending.push(Pending{expr:right,parent:0,edge:Edge::Right});pending.push(Pending{expr:left,parent:0,edge:Edge::Left});},
            _=>return Err("numeric expression changed"),
        }
        Ok((1,bytes,S::Progress))
    }
}

static NEXT_OWNER: std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
/// 🔐 Immutable indexed nodes with a non-reused process-local owner identity.
pub(super) struct ArenaOwner {id:u64,nodes:Vec<ArenaNode>,closing:bool}
impl ArenaOwner {
    /// ♻️ Retires one plain arena node; allocation retirement remains caller-funded.
    pub fn close(&mut self,fuel:usize)->(usize,bool) {self.closing=true;if fuel==0{return (0,false);} if self.nodes.pop().is_some(){(1,false)}else{(0,true)}}
    /// 📦 Returns the empty allocation for externally funded retirement.
    pub fn into_empty(self)->Result<Vec<ArenaNode>,Self> {if self.closing && self.nodes.is_empty(){Ok(self.nodes)}else{Err(self)}}
}

/// 📦 A frame retains only an arena index, never a reference into its owning actor.
#[derive(Clone,Copy)]
pub(super) struct ArenaFrame { index:usize, phase:u8 }
#[derive(Debug,PartialEq)]
pub(super) enum ArenaLowerStatus { Progress, NeedFrames(usize), Instruction(NumericInstruction), Complete }
#[derive(Default)]
pub(super) struct ArenaLowerCursor { depth:usize, started:bool, complete:bool, owner:Option<u64> }

impl ArenaLowerCursor {
    /// ⏭ Emits the same postfix order as the borrowed Expr lowerer in one-unit steps.
    pub fn advance(&mut self, owner:&ArenaOwner, frames:&mut [Option<ArenaFrame>], fuel:usize)->Result<(usize,ArenaLowerStatus),&'static str> {
        use ArenaLowerStatus as S; use NumericInstruction as I; use NumericValue as V;
        if owner.closing || self.owner.is_some_and(|id|id!=owner.id) {return Err("numeric arena owner changed");}
        if self.complete {return Ok((0,S::Complete));} if fuel==0 {return Ok((0,S::Progress));}
        let arena=&owner.nodes;
        if !self.started { if arena.is_empty(){return Err("numeric arena is empty");} if frames.is_empty(){return Ok((0,S::NeedFrames(1)));} frames[0]=Some(ArenaFrame{index:0,phase:0});self.owner=Some(owner.id);self.depth=1;self.started=true;return Ok((1,S::Progress)); }
        if self.depth==0 {self.complete=true;return Ok((1,S::Complete));}
        let frame=frames.get(self.depth-1).and_then(|f|*f).ok_or("arena frame missing")?;
        let node=*arena.get(frame.index).ok_or("arena node missing")?;
        let (child,instruction)=match (node,frame.phase) {
            (ArenaNode::Number(n),0)=>(None,Some(I::Push(V::Number(n)))), (ArenaNode::Boolean(b),0)=>(None,Some(I::Push(V::Boolean(b)))),
            (ArenaNode::Neg(child)|ArenaNode::Percent(child),0)=>(Some(child.ok_or("unlinked numeric child")?),None),
            (ArenaNode::Neg(_),1)=>(None,Some(I::Negate)), (ArenaNode::Percent(_),1)=>(None,Some(I::Percent)),
            (ArenaNode::Binary(_,left,_),0)=>(Some(left.ok_or("unlinked numeric child")?),None),
            (ArenaNode::Binary(_,_,right),1)=>(Some(right.ok_or("unlinked numeric child")?),None),
            (ArenaNode::Binary(op,_,_),2)=>(None,Some(I::Binary(op))), _=>return Err("invalid numeric arena frame"),
        };
        if let Some(child)=child {
            let needed=self.depth.checked_add(1).ok_or("numeric frame overflow")?; if frames.len()<needed{return Ok((0,S::NeedFrames(needed)));}
            if frames[self.depth].is_some(){return Err("numeric frame not empty");}
            frames[self.depth-1].as_mut().ok_or("arena frame missing")?.phase+=1;
            frames[self.depth]=Some(ArenaFrame{index:child,phase:0});self.depth+=1;return Ok((1,S::Progress));
        }
        frames[self.depth-1]=None;self.depth-=1;Ok((1,S::Instruction(instruction.ok_or("numeric instruction missing")?)))
    }
}
