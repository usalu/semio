//! 🎛️ Cheap selection eligibility for existing semantic inspector commands.
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::layer_base;

/// 🔎️ Whether the selection is exactly one text and one path or shape.
pub fn attachable(selected: &[&DrawingLayerNode]) -> bool {
    selected.len() == 2 && selected.iter().any(|layer| matches!(layer, DrawingLayerNode::Text(_))) && selected.iter().any(|layer| matches!(layer, DrawingLayerNode::Path(_) | DrawingLayerNode::Shape(_)))
}

/// 🔎️ Whether a selected text follows a path.
pub fn detachable(selected: &[&DrawingLayerNode]) -> bool {
    selected.iter().any(|layer| matches!(layer, DrawingLayerNode::Text(text) if text.path.is_some()))
}

pub struct SelectionActionEligibility {
    pub count:usize,
    pub locked:bool,
    pub same_parent:bool,
    pub convertible_shapes:bool,
    pub ungroupable_groups:bool,
    pub complete:bool,
    pub arrangement_count:usize,
    pub arrangeable:bool,
    pub geometric:bool,
    pub boolean_combinable:bool,
    pub paths:bool,
    pub outlinable:bool,
    pub booleans:bool,
    pub attachable:bool,
    pub detachable:bool,
    pub maskable:bool,
    pub masked:bool,
    pub replaceable_image:bool,
}

impl SelectionActionEligibility {
    /// 🌳️ Borrows one document traversal for parent, inherited state and effective selection boundaries.
    pub fn from_selection(document:&DrawingSnapshot,selected:&[&DrawingLayerNode],ids:&[String])->Self {
        let wanted=selected.iter().map(|layer|&layer_base(layer).id).collect::<std::collections::BTreeSet<_>>();
        let mut result=Self {
            count:selected.len(),locked:false,same_parent:true,
            convertible_shapes:selected.iter().any(|layer|matches!(layer,DrawingLayerNode::Shape(_)))&&selected.iter().all(|layer|matches!(layer,DrawingLayerNode::Shape(_)|DrawingLayerNode::Path(_))),
            ungroupable_groups:selected.iter().all(|layer|matches!(layer,DrawingLayerNode::Group(group) if !group.isolation&&group.base.opacity==1.0&&group.base.blend_mode=="normal")),
            complete:ids.iter().collect::<std::collections::BTreeSet<_>>().len()==selected.len(),arrangement_count:0,arrangeable:true,
            geometric:selected.iter().all(|layer|matches!(layer,DrawingLayerNode::Shape(_)|DrawingLayerNode::Path(_))),
            boolean_combinable:selected.iter().all(|layer|matches!(layer,DrawingLayerNode::Shape(_)|DrawingLayerNode::Path(_)|DrawingLayerNode::Boolean(_))),
            paths:selected.iter().all(|layer|matches!(layer,DrawingLayerNode::Path(_))),
            outlinable:selected.iter().all(|layer|matches!(layer,DrawingLayerNode::Text(_))||matches!(layer,DrawingLayerNode::Shape(_)|DrawingLayerNode::Path(_))&&layer_base(layer).attributes.stroke.as_ref().is_some_and(|stroke|stroke.width>0.0)),
            booleans:selected.iter().all(|layer|matches!(layer,DrawingLayerNode::Boolean(_))),
            attachable:attachable(selected),detachable:detachable(selected),
            maskable:selected.len()>=2||matches!(selected,[DrawingLayerNode::Group(_)]),
            masked:selected.iter().any(|layer|layer_base(layer).attributes.compositing.as_ref().is_some_and(|compositing|compositing.mask.is_some())),
            replaceable_image:matches!(selected,[DrawingLayerNode::Image(_)]),
        };
        let mut first_parent=None;
        let mut stack=vec![(&document.layers,0usize,None,false,true,false)];
        while let Some((layers,index,parent,inherited_lock,inherited_visible,ancestor_selected))=stack.last_mut() {
            let Some(layer)=layers.get(*index) else {stack.pop();continue;};
            *index+=1;
            let base=layer_base(layer);
            let parent=*parent;
            let locked=*inherited_lock||base.locked;
            let visible=*inherited_visible&&base.visible;
            let ancestor_selected=*ancestor_selected;
            let chosen=wanted.contains(&base.id);
            if chosen {
                result.locked|=locked;
                result.arrangeable&=!locked&&visible;
                if !ancestor_selected {result.arrangement_count+=1;}
                match first_parent {Some(first)=>result.same_parent&=first==parent,None=>first_parent=Some(parent)}
            }
            if let DrawingLayerNode::Group(group)=layer {stack.push((&group.children,0,Some(&base.id),locked,visible,ancestor_selected||chosen));}
        }
        result
    }

    /// 🧭️ Offers commands whose known structural requirements are satisfied.
    pub fn allows(&self,operation:&str)->bool {
        if matches!(operation,"unlockAll"|"showAll") {return true;}
        if operation=="invertSelection" {return self.complete;}
        if self.count==0||!self.complete{return false;}
        if operation=="lock" {return !self.locked;}
        if self.locked{return false;}
        match operation {
            "toPath"=>self.convertible_shapes,
            "hide"=>true,
            "joinPaths"=>self.geometric&&self.arrangeable,
            "combinePaths"=>self.geometric&&self.arrangeable&&self.count>=2,
            "releaseCompound"|"cutPath"=>self.paths&&self.arrangeable,
            "outlineStroke"=>self.outlinable&&self.arrangeable,
            "offsetPath"=>self.geometric&&self.arrangeable,
            "combineBoolean"=>self.boolean_combinable&&self.arrangeable&&self.same_parent&&self.count>=2,
            "flattenBoolean"=>self.booleans&&self.arrangeable,
            "flipHorizontal"|"flipVertical"|"rotateLeft90"|"rotateRight90"=>self.arrangeable&&self.arrangement_count>=1,
            "ungroup"=>self.ungroupable_groups,
            "makeClippingMask"=>self.maskable&&self.same_parent,
            "releaseClippingMask"=>self.masked,
            "attachTextToPath"=>self.attachable,
            "detachTextFromPath"=>self.detachable,
            "alignLeft"|"alignCenter"|"alignRight"|"alignTop"|"alignMiddle"|"alignBottom"=>self.arrangeable&&self.arrangement_count>=2,
            "distributeHorizontal"|"distributeVertical"=>self.arrangeable&&self.arrangement_count>=3,
            "group"|"duplicate"|"delete"|"bringForward"|"sendBackward"|"bringToFront"|"sendToBack"=>self.same_parent,
            _=>false,
        }
    }
}

/// 🖱️ The context menu's row groups for one target: clipboard rows first, then every inspector command the target is
/// eligible for. `owns_selection` says the target is the shown selection, which the clipboard commands act on.
pub fn menu_groups(eligibility:&SelectionActionEligibility,owns_selection:bool)->Vec<Vec<&'static str>> {
    const GROUPS:[&[&str];7]=[
        &["duplicate","delete"],
        &["group","ungroup","makeClippingMask","releaseClippingMask","toPath","joinPaths","combinePaths","releaseCompound","attachTextToPath","detachTextFromPath"],
        &["bringToFront","bringForward","sendBackward","sendToBack"],
        &["flipHorizontal","flipVertical","rotateLeft90","rotateRight90"],
        &["alignLeft","alignCenter","alignRight","alignTop","alignMiddle","alignBottom","distributeHorizontal","distributeVertical"],
        &["lock","hide"],
        &["invertSelection","unlockAll","showAll"],
    ];
    let held=owns_selection&&eligibility.count>0;
    let mut clipboard=Vec::new();
    if held {clipboard.push("copy");}
    if held&&!eligibility.locked {clipboard.push("cut");}
    if owns_selection {clipboard.extend(["copyAsSvg","copyAsPng"]);}
    clipboard.extend(["paste","pasteInPlace"]);
    if held {clipboard.extend(["pasteInFront","pasteBehind"]);}
    let image=if held&&eligibility.replaceable_image&&!eligibility.locked&&eligibility.complete {vec!["replaceImage"]} else {Vec::new()};
    [clipboard,image].into_iter().chain(GROUPS.iter().map(|group|group.iter().copied().filter(|operation|eligibility.allows(operation)).collect::<Vec<_>>())).filter(|group|!group.is_empty()).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🖱️menu/🦀️.rs"]
mod menu_tests;
