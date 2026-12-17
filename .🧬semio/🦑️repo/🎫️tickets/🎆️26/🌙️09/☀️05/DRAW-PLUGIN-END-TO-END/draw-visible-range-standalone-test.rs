//! 🧪️ Compile and exercise the real draft cursors against small typed stand-ins.
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_persistent;
extern crate self as semio_s_artifact_draw_drawing_model;

pub mod paged {
    pub struct PagedUtf8<const N: usize> { pub chunks: Vec<&'static str> }
    pub trait Utf8Text { fn text_chunk(&self, index: usize) -> Option<&str>; }
    impl<const N: usize> Utf8Text for PagedUtf8<N> { fn text_chunk(&self, index: usize) -> Option<&str> { self.chunks.get(index).copied() } }
}
pub mod list { pub type PagedList<T, const N: usize> = Vec<T>; }
pub mod snapshot { use crate::DrawingLayerNode; pub struct DrawingSnapshot { pub layers: Vec<DrawingLayerNode> } }
use paged::PagedUtf8;
pub struct Group { pub id: PagedUtf8<{usize::MAX}>, pub children: Vec<DrawingLayerNode> }
pub struct Boolean { pub id: PagedUtf8<{usize::MAX}> }
pub enum DrawingLayerNode { Group(Group), Boolean(Boolean), Shape(PagedUtf8<{usize::MAX}>) }
pub fn layer_id(node: &DrawingLayerNode) -> &PagedUtf8<{usize::MAX}> { match node { DrawingLayerNode::Group(g) => &g.id, DrawingLayerNode::Boolean(b) => &b.id, DrawingLayerNode::Shape(id) => id } }
#[path = "draw-visible-range-adapter.DRAFT.rs"] mod cursor;
#[path = "visible-range-streaming.DRAFT.rs"] mod range;

#[cfg(test)]
mod integration {
    use super::*;
    fn id(s: &'static str) -> PagedUtf8<{usize::MAX}> { PagedUtf8 { chunks: vec![s] } }
    fn shape(s: &'static str) -> DrawingLayerNode { DrawingLayerNode::Shape(id(s)) }
    fn doc() -> snapshot::DrawingSnapshot {
        snapshot::DrawingSnapshot { layers: vec![shape("a"), DrawingLayerNode::Group(Group { id:id("g"), children:vec![shape("x"),shape("y")] }), DrawingLayerNode::Boolean(Boolean{id:id("bool")}), shape("z")] }
    }
    fn first(id: &PagedUtf8<{usize::MAX}>) -> &str { id.chunks[0] }
    #[test]
    fn closed_group_skips_children_and_streams_exact_borrowed_range() {
        let document=doc(); let mut cursor=match cursor::DrawVisibleRows::new(&document,true,8) {Ok(cursor)=>cursor,Err(_)=>panic!("cursor")};
        let version=range::Version {source:1,expansion:1}; let mut range=range::StreamRange::new(version,8);
        let mut paths=Vec::new(); let mut turns=0;
        loop { turns+=1; assert!(turns<100); match cursor.step(|_,_,_| false) {
            cursor::DrawRowStep::Row(row)=>{let id=first(row.id);paths.push(id.to_owned());let offered=range.offer(range::Row{target:row.id,anchor:id=="a",endpoint:id=="z"},1,8,version,false);assert!(matches!(offered,range::Offer::Consumed|range::Offer::Ready));},
            cursor::DrawRowStep::Pending=>{}, cursor::DrawRowStep::Complete=>break, _=>panic!("cursor refusal")
        }}
        assert_eq!(paths,["a","g","bool","z"]);
        let selected=range.finish(version,false).unwrap(); assert_eq!(selected.iter().map(|value|first(value)).collect::<Vec<_>>(),paths);
    }
    #[test]
    fn group_defaults_and_ancestor_segments_match_visible_order() {
        let document=doc(); let mut cursor=match cursor::DrawVisibleRows::new(&document,true,8) {Ok(cursor)=>cursor,Err(_)=>panic!("cursor")}; let mut rows=Vec::new();
        loop {match cursor.step(|_,_,default_open| default_open) {
            cursor::DrawRowStep::Row(row)=>{
                if first(row.id)=="x" {
                    let mut matcher=cursor::path_match::PathMatcher::new(row.section,row.ancestors,row.id,"drawing-play-layers␟g␟x",1024,256);
                    loop {match matcher.advance(1) {cursor::path_match::MatchStep::Pending=>{},cursor::path_match::MatchStep::Equal=>break,_=>panic!("wrong logical path")}}
                }
                rows.push((first(row.id).to_owned(),row.ancestors.iter().map(|value|first(value).to_owned()).collect::<Vec<_>>(),row.parent,row.ordinal,row.sequence,row.open))
            },
            cursor::DrawRowStep::Pending=>{},cursor::DrawRowStep::Complete=>break,_=>panic!("cursor refusal")
        }}
        assert_eq!(rows.iter().map(|row|row.0.as_str()).collect::<Vec<_>>(),["a","g","x","y","bool","z"]);
        assert_eq!(rows[2].1,["g"]); assert_eq!(rows[2].2,Some(1)); assert_eq!(rows[2].3,0); assert_eq!(rows[2].4,2); assert!(rows[1].5);
    }
}
