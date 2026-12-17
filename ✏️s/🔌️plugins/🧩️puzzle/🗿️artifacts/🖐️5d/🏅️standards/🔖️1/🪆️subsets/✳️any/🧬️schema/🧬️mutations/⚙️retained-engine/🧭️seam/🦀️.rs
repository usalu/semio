//! 🧭️ The seam between the shared retained engine and the variant table of one Puzzle5d mutation type.
use super::*;
use crate::standards::v1::subsets::any::schema::document_records::{Puzzle5dFastener,Puzzle5dGrip,Puzzle5dKindCatalogs};
use crate::standards::v1::subsets::any::schema::mutations::splice_scene_rows::SpliceSceneRows as Spl;

/// 🎯️ The row set a removal command cuts away: one grip of one part, or a whole part.
pub enum Scope<'a>{Grip{part:&'a str,grip:&'a str},Part{id:&'a str}}

/// 🧱️ The payload facts the skeleton of a listed inverse needs from its command.
pub enum Shape<'a>{Add{index:Option<usize>},Replace{new_grip:&'a Puzzle5dGrip},Remove,Delete}

/// 🧭️ What the engine asks of a mutation type: its funded leaf spec, its listed and spliced leaves, and the few variant matches the engine may not know.
pub trait Puzzle5dRetained:protocol::Mutation<S,Diff=Puzzle5dDiff>+semio_framework_value::RetireOwned+Send+Sync+'static+super::listed::Selecting{
    fn spec(m:&Self)->Option<&'static Spec<Self>>;
    fn listed_leaf(m:&Self)->Option<Leaf>;
    fn part_id<'a>(m:Ref<'a,Self>)->Ref<'a,Text>;
    fn grip_id<'a>(m:Ref<'a,Self>)->Ref<'a,Text>;
    fn grip_row<'a>(m:Ref<'a,Self>)->Ref<'a,Puzzle5dGrip>;
    fn new_kind<'a>(m:Ref<'a,Self>)->Ref<'a,OptText>;
    fn new_2d_kind<'a>(m:Ref<'a,Self>)->Ref<'a,OptText>;
    fn new_label<'a>(m:Ref<'a,Self>)->Ref<'a,OptText>;
    fn new_catalogs<'a>(m:Ref<'a,Self>)->Ref<'a,Option<Puzzle5dKindCatalogs>>;
    fn connect(f:Puzzle5dFastener,tag:usize)->Self;
    fn removal_scope(m:&Self)->Option<Scope<'_>>;
    fn inverse_skeleton(leaf:Leaf,at:Option<usize>,gat:Option<usize>)->Self;
    fn grip_id_changed(m:&Self)->bool;
    fn grip_key(m:&Self)->Option<&str>;
    fn part_key(m:&Self)->Option<&str>;
    fn shape(m:&Self)->Option<Shape<'_>>;
    fn catalogs_row(new_catalogs:Option<Puzzle5dKindCatalogs>)->Self;
    fn put_tail_part_id(row:&mut Self,v:Text)->bool;
    fn put_tail_grip_id(row:&mut Self,v:Text)->bool;
    fn put_tail_grip(row:&mut Self,v:Puzzle5dGrip)->bool;
    fn put_tail_part(row:&mut Self,v:Puzzle5dPart)->bool;
    fn splice_single(m:&Self)->bool;
    fn splice_count(m:&Self)->usize;
    fn splice_edit(m:&Self,e:usize)->Option<&Spl>;
    fn splice_ref<'a>(m:Ref<'a,Self>,e:usize)->Ref<'a,Spl>;
    fn splice_out(row:&mut Self,n:usize,e:usize)->Option<&mut Spl>;
    fn splice_row(single:bool)->Self;
    fn batch_edits(row:&mut Self)->Option<&mut Vec<Spl>>;
}
