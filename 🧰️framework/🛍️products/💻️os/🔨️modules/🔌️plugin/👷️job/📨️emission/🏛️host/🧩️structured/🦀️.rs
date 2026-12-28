//! 🧩️ Bounded, allocation-free validation of one structured contribution entry.
use semio_framework_value::{DslValue,ValueError,ValueRefusalKind};
use semio_plugin_decl_emission::OriginalContributionProjection;
#[path = "📥️source/🦀️.rs"]
pub mod source;

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"structured contribution entry has an invalid shape")}
fn limit()->ValueError{ValueError::literal(ValueRefusalKind::OwnershipLimit,"structured contribution entry exceeds its declared extent")}
fn object(value:&DslValue,length:usize)->Result<&[(String,DslValue)],ValueError>{
    match value{DslValue::Object(rows) if rows.len()==length=>Ok(rows),_=>Err(invalid())}
}
fn optional<'a>(rows:&'a[(String,DslValue)],key:&str)->Result<Option<&'a DslValue>,ValueError>{
    let mut found=None;
    for (name,value) in rows{if name==key{if found.is_some(){return Err(invalid())}found=Some(value)}}
    Ok(found)
}
fn unique<'a>(rows:&'a[(String,DslValue)],key:&str)->Result<&'a DslValue,ValueError>{optional(rows,key)?.ok_or_else(invalid)}
fn text(value:&DslValue)->Result<&str,ValueError>{value.as_str().ok_or_else(invalid)}

/// 📏️ Counts entered JSON values and object keys without retaining input.
#[derive(Default)]
pub struct StructuredInputExtent{items:usize}
impl StructuredInputExtent{
    /// ➕️ Accounts for one writer frontier node and refuses declared item or container depth overflow.
    pub fn enter(&mut self,path_depth:usize,container:bool,keys:usize,octets:usize,policy:OriginalContributionProjection)->Result<(),ValueError>{
        if container&&path_depth.checked_add(1).ok_or_else(limit)?>policy.maximum_depth{return Err(limit())}
        let added=1usize.checked_add(keys).and_then(|value|value.checked_add(octets)).ok_or_else(limit)?;
        let items=self.items.checked_add(added).ok_or_else(limit)?;
        if items>policy.maximum_items{return Err(limit())}
        self.items=items;Ok(())
    }
    /// 🔢️ Number of values and keys observed so far.
    pub fn items(&self)->usize{self.items}
}

/// 🧮️ One validated field per step; no source value is copied or retained by this cursor.
#[derive(Default)]
pub struct StructuredEntryValidation{field:usize,subfield:usize,bytes:usize,selected:bool,done:bool}
impl StructuredEntryValidation{
    /// ⏳️ Validates the exact record and advances one payload field.
    pub fn step(&mut self,entry:&DslValue,policy:OriginalContributionProjection,maximum_entry_bytes:usize)->Result<bool,ValueError>{
        if self.done{return Ok(true)}
        if policy.payload_fields.len()>63||!policy.payload_fields.contains(&"appId")||maximum_entry_bytes==0{return Err(invalid())}
        let row=object(entry,2)?;
        let plugin=text(unique(row,"pluginId")?)?;
        let topic_value=unique(row,"topicContribution")?;
        if matches!(topic_value,DslValue::Null){self.done=true;return Ok(true)}
        let topic=object(topic_value,2)?;
        let name=text(unique(topic,"topic")?)?;
        let payload_value=unique(topic,"payload")?;
        let payload=match payload_value{DslValue::Object(rows)=>rows.as_slice(),_=>{self.done=true;return Ok(true)}};
        if self.field==0{
            if name!=policy.topic {self.done=true;return Ok(true)}
            for key in policy.payload_fields{match optional(payload,key)?{Some(value) if value.as_str().is_some()||(*key=="label"&&matches!(value,DslValue::Object(_)))=>{},_=>{self.done=true;return Ok(true)}}}
            if text(unique(payload,"appId")?)?!=policy.app_id{self.done=true;return Ok(true)}
            if payload.len()>63{return Err(limit())}
            self.selected=true;
            if plugin.len()>policy.maximum_string_bytes||name.len()>policy.maximum_string_bytes{return Err(limit())}
            self.bytes=plugin.len().checked_add(name.len()).ok_or_else(limit)?;
        }
        if self.field<payload.len(){
            let (key,field)=&payload[self.field];
            if payload[..self.field].iter().any(|(previous,_)|previous==key){return Err(invalid())}
            if key=="label" {if let DslValue::Object(labels)=field{
                if labels.is_empty()||labels.len()>16{return Err(invalid())}
                if self.subfield<labels.len(){
                    let (language,value)=&labels[self.subfield];
                    if language.is_empty()||language.len()>35||labels[..self.subfield].iter().any(|(previous,_)|previous==language){return Err(invalid())}
                    let value=text(value)?;if value.len()>policy.maximum_string_bytes{return Err(limit())}
                    self.bytes=self.bytes.checked_add(value.len()).ok_or_else(limit)?;
                    if self.bytes>maximum_entry_bytes{return Err(limit())}
                    self.subfield+=1;return Ok(false)
                }
                self.subfield=0;self.field+=1;return Ok(false)
            }}
            let value=text(field)?;
            if value.len()>policy.maximum_string_bytes{return Err(limit())}
            if key.as_str()=="appId"&&value!=policy.app_id{return Err(invalid())}
            self.bytes=self.bytes.checked_add(value.len()).ok_or_else(limit)?;
            if self.bytes>maximum_entry_bytes{return Err(limit())}
            self.field+=1;
            return Ok(false)
        }
        self.done=true;Ok(true)
    }
    /// 📏️ UTF-8 bytes in the record string values; serialized bytes require writer measurement.
    pub fn string_bytes(&self)->usize{self.bytes}
    /// ✅️ Whether this entry is addressed to the declared receiver.
    pub fn selected(&self)->bool{self.selected}
}


fn addressed_structured(value:&DslValue,policy:OriginalContributionProjection)->bool{
    let Ok(row)=object(value,2)else{return false};
    let Ok(topic_value)=unique(row,"topicContribution")else{return false};
    let Ok(topic)=object(topic_value,2)else{return false};
    if unique(topic,"topic").ok().and_then(DslValue::as_str)!=Some(policy.topic){return false}
    let Ok(DslValue::Object(payload))=unique(topic,"payload")else{return false};
    if unique(payload,"appId").ok().and_then(DslValue::as_str)!=Some(policy.app_id){return false}
    policy.payload_fields.iter().all(|key|optional(payload,key).ok().flatten().is_some_and(|value|value.as_str().is_some()||(*key=="label"&&matches!(value,DslValue::Object(_)))))
}

/// 📚️ Bounded incremental validation of a borrowed, unchanged catalog.
/// 🌳️ One bounded source node per step, including unselected records.
struct SourceComplexity{depth:usize,items:usize,started:bool,done:bool}
impl Default for SourceComplexity{fn default()->Self{Self{depth:0,items:0,started:false,done:false}}}
impl SourceComplexity{
    fn step(&mut self,source:&DslValue,policy:OriginalContributionProjection,path:&mut Vec<usize>)->Result<bool,ValueError>{
        if self.done{return Ok(true)}
        if !self.started{self.started=true}else{
            if self.depth==0{self.done=true;return Ok(true)}
            let mut parent=source;
            for index in &path[..self.depth-1]{parent=match parent{DslValue::Array(rows)=>&rows[*index],DslValue::Object(rows)=>&rows[*index].1,_=>return Err(invalid())}}
            let length=match parent{DslValue::Array(rows)=>rows.len(),DslValue::Object(rows)=>rows.len(),_=>return Err(invalid())};
            let slot=self.depth-1;path[slot]+=1;
            if path[slot]>=length{path.pop();self.depth-=1;return Ok(false)}
        }
        let mut value=source;
        for index in &path[..self.depth]{value=match value{DslValue::Array(rows)=>&rows[*index],DslValue::Object(rows)=>{let (key,value)=&rows[*index];if key.len()>policy.maximum_string_bytes{return Err(limit())}value},_=>return Err(invalid())}}
        if self.depth>policy.maximum_depth{return Err(limit())}
        self.items=self.items.checked_add(1).ok_or_else(limit)?;if self.items>policy.maximum_items{return Err(limit())}
        if let DslValue::String(text)=value{if text.len()>policy.maximum_string_bytes{return Err(limit())}}
        let children=match value{DslValue::Array(rows)=>rows.len(),DslValue::Object(rows)=>rows.len(),_=>0};
        if children>0{if self.depth>=policy.maximum_depth{return Err(limit())}if path.len()==path.capacity(){return Err(limit())}path.push(0);self.depth+=1;self.started=false}
        Ok(false)
    }
}

/// 📚️ Bounded incremental validation of a borrowed, unchanged catalog.
#[derive(Default)]
pub struct StructuredCatalogValidation{entry:usize,selected:usize,bytes:usize,current:StructuredEntryValidation,complexity:SourceComplexity,source:Option<usize>,done:bool}
impl StructuredCatalogValidation{
    /// ⏳️ Advances at most one entry-field check and refuses an aggregate overflow.
    pub fn step(&mut self,source:&DslValue,policy:OriginalContributionProjection,maximum_entry_bytes:usize,maximum_total_bytes:usize,path:&mut Vec<usize>)->Result<bool,ValueError>{
        let identity=source as *const DslValue as usize;
        if self.source.is_some_and(|current|current!=identity){return Err(invalid())}
        let values=match source{DslValue::Array(values)=>values,_=>return Err(invalid())};
        if values.len()>policy.maximum_items{return Err(limit())}
        if self.source.is_none(){self.source=Some(identity)}
        if self.done{return Ok(true)}
        if values.is_empty(){if policy.maximum_items==0{return Err(limit())}self.done=true;return Ok(true)}
        if !self.complexity.step(source,policy,path)?{return Ok(false)}
        if self.entry==values.len(){self.done=true;return Ok(true)}
        if self.current.step(&values[self.entry],policy,maximum_entry_bytes)?{
            if self.current.selected(){self.selected=self.selected.checked_add(1).ok_or_else(limit)?;if self.selected>policy.maximum_modules{return Err(limit())}}
            self.bytes=self.bytes.checked_add(self.current.string_bytes()).ok_or_else(limit)?;
            if self.bytes>maximum_total_bytes{return Err(limit())}
            self.current=StructuredEntryValidation::default();self.entry+=1;
        }
        Ok(false)
    }
    /// 📐️ Whether traversal may need a funded path slot before its next step.
    pub fn needs_path_capacity(&self,path:&Vec<usize>)->bool{!self.complexity.done&&path.len()==path.capacity()}
    /// 📏️ UTF-8 bytes in validated values; output bytes are measured by the serializer.
    pub fn string_bytes(&self)->usize{self.bytes}
    /// ✅️ Number of addressed entries validated so far.
    pub fn selected(&self)->usize{self.selected}
}

#[cfg(test)]
#[path="../🧪️tests/🧩️structured/🦀️.rs"]
mod tests;
