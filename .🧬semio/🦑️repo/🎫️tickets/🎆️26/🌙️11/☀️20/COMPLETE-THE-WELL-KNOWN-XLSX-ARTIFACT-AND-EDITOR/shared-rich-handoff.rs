
/// 🧵️ Reports exact shared-string selection and one original text-group path.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SharedRichStatus {
    Progress, NeedPathBytes(usize), MissingRelationship, MissingTable,
    IndexOutOfBounds, Selected, Text(crate::rich_string_cursor::RichTextPath), Complete,
}

/// 📚️ Borrows one externally leased immutable snapshot and retains the paid entry selection.
pub struct SharedRichCursor<'a> {
    snapshot:&'a XlsxSnapshot, workbook:&'a [u8], namespace:&'a str, index:usize,
    table:SharedStringTableCursor, text:crate::rich_string_cursor::RichTextCursor, phase:u8,
}
impl<'a> SharedRichCursor<'a> {
    /// 🔒️ Binds a caller-owned snapshot lease, workbook, table namespace and target ordinal.
    pub fn new(snapshot:&'a XlsxSnapshot,workbook:&'a [u8],namespace:&'a str,index:usize)->Result<Self,&'static str>{
        if !SPREADSHEETML_NAMESPACES.contains(&namespace){return Err("invalid shared-string table namespace");}
        Ok(Self{snapshot,workbook,namespace,index,table:SharedStringTableCursor::default(),text:crate::rich_string_cursor::RichTextCursor::default(),phase:0})
    }
    /// 📍️ Borrows the paid entry directly from the same immutable snapshot.
    pub fn selected_entry(&self)->Option<&'a XmlNode>{self.table.entry(self.snapshot)}

    /// ⏭️ Retains selection and returns paths into that same original entry without reselecting it.
    pub fn advance(&mut self,path:&mut [u8],grant:usize)->Result<(usize,SharedRichStatus),&'static str>{
        use SharedRichStatus as S;
        if self.phase==2{return Ok((0,S::Complete));}
        if self.phase==0 {
            let (work,status)=self.table.advance_for_namespaces(self.snapshot,self.workbook,self.index,path,&[self.namespace],grant)?;
            return Ok((work,match status {
                SharedStringTableStatus::Progress=>S::Progress,
                SharedStringTableStatus::NeedBytes(n)=>S::NeedPathBytes(n),
                SharedStringTableStatus::Complete=>{
                    if self.table.entry(self.snapshot).is_some(){self.phase=1;S::Selected}
                    else {self.phase=2;
                        if self.table.relationship.target(&self.snapshot.opc).is_none(){S::MissingRelationship}
                        else if !matches!(self.table.root(self.snapshot),Some(XmlNode::Element{..})){S::MissingTable}
                        else {S::IndexOutOfBounds}
                    }
                }
            }));
        }
        let root=self.table.root(self.snapshot).ok_or("shared-string table changed")?;
        let entry=self.table.entry(self.snapshot).ok_or("shared-string entry changed")?;
        let (work,status)=self.text.advance(&[root,entry],self.namespace,grant)?;
        Ok((work,match status {
            crate::rich_string_cursor::RichTextTurn::Pending=>S::Progress,
            crate::rich_string_cursor::RichTextTurn::Text(path)=>S::Text(path),
            crate::rich_string_cursor::RichTextTurn::Done=>{self.phase=2;S::Complete}
        }))
    }
}
