//! 🗄️ One proposed parent page read as a graph of its own: the proposal beside the stories and links its frames may name, without building a candidate document.
use super::super::graph::*;
use crate::{snapshot::LayoutSnapshot,DrawingSourceAddress,Frame,Layer,LayoutDrawingMember,LayoutRect,TextStyleRun};
/// 🧳️ Borrowed header and content of a proposed parent page with the document it would join.
#[derive(Clone,Copy)]
pub struct ParentProposal<'a>{pub id:&'a str,pub name:&'a str,pub width:f64,pub height:f64,pub layers:&'a[Layer],pub frames:&'a[Frame],pub document:&'a LayoutSnapshot}
/// 👁️ A nonallocating accessor from a mutation, its base and a parent row to the proposal they describe.
pub type ParentProposalView<M>=for<'a>fn(&'a M,&'a LayoutSnapshot,usize)->ParentProposal<'a>;
impl LayoutGraphRead for ParentProposal<'_>{
 fn schema(&self)->&str{&self.document.schema}fn grid(&self)->GridRead{self.document.grid()}
 fn paragraph_count(&self)->usize{0}fn paragraph(&self,row:usize)->ParagraphRead<'_>{self.document.paragraph(row)}
 fn character_count(&self)->usize{0}fn character(&self,row:usize)->CharacterRead<'_>{self.document.character(row)}
 fn story_count(&self)->usize{self.document.stories.len()}fn story(&self,row:usize)->StoryRead<'_>{self.document.story(row)}fn run_count(&self,_:usize)->usize{0}fn run(&self,story:usize,row:usize)->&TextStyleRun{self.document.run(story,row)}
 fn link_count(&self)->usize{self.document.links.len()}fn link_id(&self,row:usize)->&str{self.document.link_id(row)}
 fn parent_count(&self)->usize{1}fn parent(&self,_:usize)->ParentRead<'_>{ParentRead{id:self.id,name:self.name,width:self.width,height:self.height}}
 fn spread_count(&self)->usize{0}fn spread(&self,row:usize)->SpreadRead<'_>{self.document.spread(row)}fn spread_page_count(&self,_:usize)->usize{0}fn spread_page(&self,spread:usize,row:usize)->&str{self.document.spread_page(spread,row)}
 fn page_count(&self)->usize{0}fn page(&self,row:usize)->PageRead<'_>{self.document.page(row)}fn guide_count(&self,_:usize)->usize{0}fn guide(&self,page:usize,row:usize)->&LayoutRect{self.document.guide(page,row)}
 fn layer_count(&self,_:ContentOwner)->usize{self.layers.len()}fn layer_id(&self,_:ContentOwner,row:usize)->&str{&self.layers[row].id}
 fn cached_layer_count(&self,_:ContentOwner)->usize{self.layers.len()}fn cached_layer(&self,_:ContentOwner,row:usize)->&str{&self.layers[row].id}
 fn member_count(&self,_:ContentOwner,_:usize)->usize{0}fn member(&self,owner:ContentOwner,layer:usize,row:usize)->&str{self.document.member(owner,layer,row)}
 fn frame_count(&self,_:ContentOwner)->usize{self.frames.len()}fn frame(&self,_:ContentOwner,row:usize)->FrameRead<'_>{(&self.frames[row]).into()}
 fn override_count(&self,_:usize)->usize{0}fn page_override(&self,page:usize,row:usize)->OverrideRead<'_>{self.document.page_override(page,row)}
 fn drawing(&self,_:DrawingSourceAddress)->Option<&LayoutDrawingMember>{None}
}
