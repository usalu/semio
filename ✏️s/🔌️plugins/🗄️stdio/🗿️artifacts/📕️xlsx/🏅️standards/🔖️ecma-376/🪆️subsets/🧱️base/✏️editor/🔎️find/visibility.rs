//! 👁 Paid, allocation-free visible ordinal lookup for a worksheet point.
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_cells::{WorksheetCellCursor,WorksheetCellStatus};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    snapshot::WorksheetAttributeCursor,
    vocabulary::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor,SML_NS,SML_NS_STRICT,XLSX_MAX_ROW,XLSX_MAX_COLUMN,sheet_id::{SheetIdCursor,SheetIdStatus}},
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🚦 A point is either visible at compact zero-based coordinates or hidden.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VisibilityPoint { Visible { row:u32,column:u32 }, Hidden }

#[derive(Clone,Copy,Debug,Default)]
struct BooleanField { offset:usize, len:u8, bytes:[u8;5], trailing:bool }
impl BooleanField {
    fn step(&mut self,text:&str)->Result<Option<bool>,&'static str>{
        if let Some(character)=text.get(self.offset..).and_then(|tail|tail.chars().next()){
            self.offset+=character.len_utf8();
            if character.is_whitespace(){if self.len>0{self.trailing=true}return Ok(None)}
            if !character.is_ascii()||self.trailing||self.len as usize==self.bytes.len(){return Err("invalid worksheet visibility flag")}
            self.bytes[self.len as usize]=character as u8;self.len+=1;return Ok(None)
        }
        match &self.bytes[..self.len as usize] { b"0"|b"false"=>Ok(Some(false)),b"1"|b"true"=>Ok(Some(true)),_=>Err("invalid worksheet visibility flag") }
    }
}

/// 🧭 Scans one original worksheet and computes a point without retaining XML or allocating.
#[derive(Clone,Copy,Debug,Default)]
pub struct VisibilityPointCursor {
    root:Option<usize>, row:u32, column:u32, phase:u8, strict:bool,
    root_name:WorksheetQualifiedNameCursor,root_namespace:WorksheetNamespaceCursor,
    name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,
    attribute:WorksheetAttributeCursor,number:SheetIdCursor,boolean:BooleanField,
    child:usize,item:usize,format_seen:bool,data_seen:bool,default_hidden:bool,
    first:u32,last:u32,column_hidden:bool,column_previous:u32,column_hidden_before:u32,column_target_hidden:bool,
    rows:WorksheetCellCursor,row_path:[usize;2],row_position:u32,previous_row:u32,
    hidden_before:u32,visible_before:u32,row_target_hidden:Option<bool>,
}
impl VisibilityPointCursor {
    /// 🎯 Binds a physical one-based row and zero-based column.
    pub fn new(row:u32,column:u32)->Result<Self,&'static str>{
        if !(1..=XLSX_MAX_ROW).contains(&row)||column>XLSX_MAX_COLUMN{return Err("worksheet visibility coordinate is out of range")}
        Ok(Self{row,column,..Self::default()})
    }
    fn reset_name(&mut self){self.name=Default::default();self.namespace=Default::default()}
    fn reset_attribute(&mut self){self.attribute=Default::default();self.number=Default::default();self.boolean=Default::default()}
    fn child<'a>(&self,root:&'a XmlNode)->Result<&'a XmlNode,&'static str>{
        let XmlNode::Element{children,..}=root else{return Err("worksheet root changed")};
        children.get(self.child).ok_or("worksheet child changed")
    }
    fn item<'a>(&self,root:&'a XmlNode)->Result<&'a XmlNode,&'static str>{
        let XmlNode::Element{children,..}=self.child(root)? else{return Err("worksheet columns changed")};
        children.get(self.item).ok_or("worksheet column changed")
    }
    fn row_node<'a>(&self,root:&'a XmlNode)->Result<(&'a XmlNode,&'a XmlNode),&'static str>{
        let XmlNode::Element{children,..}=root else{return Err("worksheet root changed")};
        let data=children.get(self.row_path[0]).ok_or("worksheet data changed")?;
        let XmlNode::Element{children,..}=data else{return Err("worksheet data changed")};
        Ok((data,children.get(self.row_path[1]).ok_or("worksheet row changed")?))
    }
    fn uri(&self)->&'static str{if self.strict{SML_NS_STRICT}else{SML_NS}}
    fn next_child(&mut self){self.child+=1;self.reset_name();self.phase=2}
    fn next_item(&mut self){self.item+=1;self.reset_name();self.reset_attribute();self.phase=6}
    fn bool_value(&mut self,node:&XmlNode)->Result<Option<bool>,&'static str>{
        let text=self.attribute.value(node).ok_or("worksheet visibility attribute changed")?;
        self.boolean.step(text)
    }
    /// ⏭ Performs one bounded name, namespace, coordinate, attribute, value or state unit.
    pub fn advance(&mut self,root:&XmlNode)->Result<Option<VisibilityPoint>,&'static str>{
        let id=root as *const XmlNode as usize;
        if self.root.is_some_and(|prior|prior!=id){return Err("worksheet visibility source changed")}
        self.root=Some(id);
        let XmlNode::Element{name:root_name,children,..}=root else{return Err("worksheet root is not an element")};
        match self.phase {
            0=>{if self.root_name.advance(root_name,1).1{self.phase=1}},
            1=>{
                let(prefix,local)=self.root_name.parts(root_name).ok_or("worksheet name changed")?;
                if self.root_namespace.advance(&[root],prefix,1).1{
                    let uri=self.root_namespace.namespace(&[root]).or_else(||prefix.is_empty().then_some("")).ok_or("unbound worksheet namespace")?;
                    if local!="worksheet"||(uri!=SML_NS&&uri!=SML_NS_STRICT){return Err("invalid worksheet namespace")}
                    self.strict=uri==SML_NS_STRICT;self.phase=2;
                }
            },
            2=>{
                let Some(node)=children.get(self.child) else{self.phase=16;return Ok(None)};
                if matches!(node,XmlNode::Element{..}){self.phase=3}else{self.child+=1}
            },
            3=>{let XmlNode::Element{name,..}=self.child(root)? else{return Err("worksheet child changed")};if self.name.advance(name,1).1{self.phase=4}},
            4=>{
                let node=self.child(root)?;let XmlNode::Element{name,..}=node else{return Err("worksheet child changed")};
                let(prefix,local)=self.name.parts(name).ok_or("worksheet child name changed")?;let scope=[root,node];
                if self.namespace.advance(&scope,prefix,1).1{
                    let uri=self.namespace.namespace(&scope).or_else(||prefix.is_empty().then_some("")).ok_or("unbound worksheet child namespace")?;
                    if uri!=self.uri(){self.next_child()}
                    else if local=="sheetFormatPr"{if self.format_seen{return Err("duplicate sheetFormatPr")}self.format_seen=true;self.reset_attribute();self.phase=5}
                    else if local=="cols"{self.item=0;self.reset_name();self.phase=6}
                    else{if local=="sheetData"{if self.data_seen{return Err("duplicate sheetData")}self.data_seen=true}self.next_child()}
                }
            },
            5=>{
                let node=self.child(root)?;let scope=[root,node];
                if self.attribute.advance_for(&scope,"zeroHeight",&[""],1)?.1{
                    if self.attribute.value(node).is_some(){self.boolean=Default::default();self.phase=20}else{self.next_child()}
                }
            },
            20=>{let node=self.child(root)?;if let Some(value)=self.bool_value(node)?{self.default_hidden=value;self.next_child()}},
            6=>{
                let node=self.child(root)?;let XmlNode::Element{children,..}=node else{return Err("worksheet columns changed")};
                let Some(item)=children.get(self.item) else{self.next_child();return Ok(None)};
                if matches!(item,XmlNode::Element{..}){self.phase=7}else{self.item+=1}
            },
            7=>{let XmlNode::Element{name,..}=self.item(root)? else{return Err("worksheet column changed")};if self.name.advance(name,1).1{self.phase=8}},
            8=>{
                let group=self.child(root)?;let node=self.item(root)?;let XmlNode::Element{name,..}=node else{return Err("worksheet column changed")};
                let(prefix,local)=self.name.parts(name).ok_or("worksheet column name changed")?;let scope=[root,group,node];
                if self.namespace.advance(&scope,prefix,1).1{
                    let uri=self.namespace.namespace(&scope).or_else(||prefix.is_empty().then_some("")).ok_or("unbound worksheet column namespace")?;
                    if local=="col"&&uri==self.uri(){self.reset_attribute();self.phase=9}else{self.next_item()}
                }
            },
            9|11=>{
                let group=self.child(root)?;let node=self.item(root)?;let scope=[root,group,node];let key=if self.phase==9{"min"}else{"max"};
                if self.attribute.advance_for(&scope,key,&[""],1)?.1{
                    if self.attribute.value(node).is_none(){return Err("column visibility bound missing")}
                    self.number=Default::default();self.phase=if self.phase==9{10}else{12};
                }
            },
            10|12=>{
                let node=self.item(root)?;let text=self.attribute.value(node).ok_or("column visibility bound changed")?;
                match self.number.advance(text,1).1{
                    SheetIdStatus::Pending=>{},
                    SheetIdStatus::Invalid=>return Err("invalid column visibility bound"),
                    SheetIdStatus::Value(value)=>{
                        let value=u32::try_from(value).map_err(|_|"invalid column visibility bound")?;
                        if self.phase==10{self.first=value;self.reset_attribute();self.phase=11}
                        else{self.last=value;if self.first==0||self.last<self.first||self.last>XLSX_MAX_COLUMN+1{return Err("invalid column visibility bound")}self.reset_attribute();self.phase=13}
                    }
                }
            },
            13=>{
                let group=self.child(root)?;let node=self.item(root)?;let scope=[root,group,node];
                if self.attribute.advance_for(&scope,"hidden",&[""],1)?.1{
                    if self.attribute.value(node).is_some(){self.boolean=Default::default();self.phase=14}else{self.next_item()}
                }
            },
            14=>{let node=self.item(root)?;if let Some(value)=self.bool_value(node)?{self.column_hidden=value;self.phase=15}},
            15=>{
                let start=self.first-1;let end=self.last;
                if start<self.column_previous{return Err("unsorted or overlapping column visibility")}
                self.column_previous=end;
                if self.column_hidden {
                    self.column_hidden_before=self.column_hidden_before.checked_add(end.min(self.column).saturating_sub(start.min(self.column))).ok_or("column visibility overflow")?;
                    if start<=self.column&&self.column<end{self.column_target_hidden=true}
                }
                self.next_item();
            },
            16=>match self.rows.advance(root,1)?.1{
                WorksheetCellStatus::Row{row,..}=>{
                    if row<=self.previous_row{return Err("unsorted or duplicate worksheet rows")}
                    self.previous_row=row;self.row_position=row-1;self.row_path=self.rows.current_row_path().ok_or("worksheet row path missing")?;
                    self.reset_attribute();self.phase=17;
                },
                WorksheetCellStatus::Complete=>{self.rows.sheet_data_index(root)?;self.phase=19},
                _=>{}
            },
            17=>{
                let(data,node)=self.row_node(root)?;let scope=[root,data,node];
                if self.attribute.advance_for(&scope,"hidden",&[""],1)?.1{
                    if self.attribute.value(node).is_some(){self.boolean=Default::default();self.phase=18}else{if !self.rows.skip_current_row(){return Err("worksheet row cursor changed")}self.phase=16}
                }
            },
            18=>{
                let(_,node)=self.row_node(root)?;
                if let Some(hidden)=self.bool_value(node)?{
                    if self.row_position<self.row-1{if hidden{self.hidden_before+=1}else{self.visible_before+=1}}
                    if self.row_position==self.row-1{self.row_target_hidden=Some(hidden)}
                    if !self.rows.skip_current_row(){return Err("worksheet row cursor changed")}self.phase=16;
                }
            },
            19=>{
                let row_hidden=self.row_target_hidden.unwrap_or(self.default_hidden);
                if row_hidden||self.column_target_hidden{return Ok(Some(VisibilityPoint::Hidden))}
                let row=if self.default_hidden{self.visible_before}else{(self.row-1).checked_sub(self.hidden_before).ok_or("row visibility underflow")?};
                let column=self.column.checked_sub(self.column_hidden_before).ok_or("column visibility underflow")?;
                return Ok(Some(VisibilityPoint::Visible{row,column}))
            },
            _=>return Err("invalid worksheet visibility cursor"),
        }
        Ok(None)
    }
}
