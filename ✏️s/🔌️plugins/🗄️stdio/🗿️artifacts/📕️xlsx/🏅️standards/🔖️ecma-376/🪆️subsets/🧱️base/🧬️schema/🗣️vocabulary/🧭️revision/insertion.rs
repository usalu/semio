//! 🌱 Borrowed worksheet revision with one separately staged row or cell inserted.
use super::{XmlNode,XmlRevisionView,stable::StableRevisionView};

/// 📍 Physical insertion site already validated by the worksheet planner.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetChildInsertion {
    Row { sheet_data:usize, row:usize },
    Cell { sheet_data:usize, row:usize, cell:usize },
}

/// 🧮 Views the original worksheet with one staged node inserted at its physical position.
#[derive(Clone, Copy)]
pub struct WorksheetInsertionView<'a> {
    root:&'a XmlNode,
    parent:&'a XmlNode,
    inserted:&'a XmlNode,
    index:usize,
    successor:Option<&'a XmlNode>,
}
impl<'a> WorksheetInsertionView<'a> {
    /// 🔎 Locates the insertion parent without traversing the source or copying the staged node.
    pub fn new(root:&'a XmlNode, inserted:&'a XmlNode, site:WorksheetChildInsertion)->Result<Self,&'static str> {
        let (sheet_data,row,cell)=match site {
            WorksheetChildInsertion::Row{sheet_data,row}=>(sheet_data,row,None),
            WorksheetChildInsertion::Cell{sheet_data,row,cell}=>(sheet_data,row,Some(cell)),
        };
        let sheet=children(root)?.get(sheet_data).ok_or("worksheet sheetData missing")?;
        let (parent,index)=match cell {
            None=>(sheet,row),
            Some(cell)=>(children(sheet)?.get(row).ok_or("worksheet row missing")?,cell),
        };
        let siblings=children(parent)?;
        if index>siblings.len() || siblings.len().checked_add(1).is_none() { return Err("worksheet insertion child missing"); }
        if std::ptr::eq(inserted,root) || std::ptr::eq(inserted,sheet) || std::ptr::eq(inserted,parent) {
            return Err("worksheet insertion would recursively contain its parent");
        }
        Ok(Self{root,parent,inserted,index,successor:None})
    }
    /// 🧷 Removes the validated final `r` attribute from a later original sibling.
    pub fn with_unanchored_successor(root:&'a XmlNode, inserted:&'a XmlNode, site:WorksheetChildInsertion, successor:usize)->Result<Self,&'static str> {
        if !matches!(site,WorksheetChildInsertion::Cell{..}) { return Err("successor unanchor requires cell insertion"); }
        let mut view=Self::new(root,inserted,site)?;
        if successor<view.index { return Err("successor must follow inserted cell"); }
        let node=children(view.parent)?.get(successor).ok_or("successor cell missing")?;
        let XmlNode::Element{attrs,..}=node else { return Err("successor cell is not an element"); };
        if attrs.last().is_none_or(|a|a.name!="r") { return Err("successor final anchor missing"); }
        view.successor=Some(node); Ok(view)
    }
}
impl<'a> XmlRevisionView for WorksheetInsertionView<'a> {
    type Node=&'a XmlNode;
    fn root(&self)->Self::Node { self.root }
    fn header(&self,node:Self::Node)->(&XmlNode,Option<usize>) {
        (node,children(node).ok().map(|children|children.len()+usize::from(std::ptr::eq(node,self.parent))))
    }
    fn attribute_count(&self,node:Self::Node)->Option<usize> {
        let XmlNode::Element{attrs,..}=node else{return None};
        Some(attrs.len()-usize::from(self.successor.is_some_and(|target|std::ptr::eq(node,target))))
    }
    fn attribute(&self,node:Self::Node,index:usize)->Option<(&str,&str)> {
        let XmlNode::Element{attrs,..}=node else{return None};
        let count=attrs.len()-usize::from(self.successor.is_some_and(|target|std::ptr::eq(node,target)));
        if index>=count{return None} attrs.get(index).map(|a|(a.name.as_str(),a.value.as_str()))
    }
    fn child(&self,node:Self::Node,index:usize)->Option<Self::Node> {
        if std::ptr::eq(node,self.parent) {
            if index==self.index { return Some(self.inserted); }
            return children(node).ok()?.get(index.checked_sub(usize::from(index>self.index))?);
        }
        children(node).ok()?.get(index)
    }
}
impl StableRevisionView for WorksheetInsertionView<'_> {}
fn children(node:&XmlNode)->Result<&[XmlNode],&'static str> {
    match node { XmlNode::Element{children,..}=>Ok(children),_=>Err("worksheet insertion descends through a non-element") }
}
