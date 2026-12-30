//! 🧩️ Typed, domain-neutral block-list scene records.
use semio_ui_scene_doc::{value_decode, value_push, value_push_option, SceneDoc};
use protocol::value::{DslValue,FromValue,ToValue,ValueError,ValueRefusalKind};
use serde::{Serialize,Deserialize};

/// 🧬️ Enforces closed field ownership and nonempty metadata from the canonical schema.
fn block_list_fields(entries:&[(String,DslValue)],fields:&[&str],nonempty:&[&str])->Result<(),ValueError> {
    for (name,_) in entries {
        if !fields.contains(&name.as_str()) {return Err(ValueError::new(ValueRefusalKind::InvalidValue,format!("unknown block-list field `{name}`")));}
    }
    for name in fields {
        if entries.iter().filter(|(key,_)|key.as_str()==*name).count()>1 {return Err(ValueError::new(ValueRefusalKind::InvalidValue,format!("duplicate block-list field `{name}`")));}
    }
    for name in nonempty {
        if entries.iter().any(|(key,value)|key.as_str()==*name&&value.as_str()==Some("")) {return Err(ValueError::new(ValueRefusalKind::InvalidValue,format!("empty block-list field `{name}`")));}
    }
    Ok(())
}

/// 🎫️ Validates one required nonempty metadata string through the independent Serde facet.
fn block_list_text<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<String,D::Error> {
    let value=String::deserialize(deserializer)?;
    if value.is_empty() {return Err(serde::de::Error::custom("block-list metadata must be nonempty"));}
    Ok(value)
}

/// 🟢️ Admits a present optional value while its absent field retains the canonical default.
fn block_list_optional<'de,D:serde::Deserializer<'de>,T:Deserialize<'de>>(deserializer:D)->Result<Option<T>,D::Error> {
    Option::<T>::deserialize(deserializer)?.map(Some).ok_or_else(||serde::de::Error::custom("present block-list fields must not be null"))
}

/// 🗃️ Admits a present group name only when it is nonempty.
fn block_list_group<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<Option<String>,D::Error> {
    let value=block_list_optional::<D,String>(deserializer)?;
    if value.as_deref()==Some("") {return Err(serde::de::Error::custom("block-list metadata must be nonempty"));}
    Ok(value)
}

/// 🌱️ Preserves the distinction between an absent field and a refused explicit null.
fn block_list_optional_value<T:FromValue>(entries:&[(String,DslValue)],name:&str)->Result<Option<T>,ValueError> {
    match entries.iter().find(|(key,_)|key.as_str()==name) {None=>Ok(None),Some((_,value))=>T::from_value(value.clone()).map(Some).map_err(|error|error.under(name))}
}

/// 🧭️ The owned BlockListSelectionTarget scene record.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct BlockListSelectionTarget {
    #[serde(deserialize_with="block_list_text")]
    pub granularity: String,
    #[serde(deserialize_with="block_list_text")]
    pub id: String,
}

impl ToValue for BlockListSelectionTarget {
    fn to_value(&self)->DslValue {
        let mut entries=Vec::new();
        value_push(&mut entries,"granularity",&self.granularity);
        value_push(&mut entries,"id",&self.id);
        DslValue::Object(entries)
    }
}

impl FromValue for BlockListSelectionTarget {
    fn from_value(value:DslValue)->Result<Self,ValueError> {
        let entries=value.into_object()?;
        block_list_fields(&entries,&["granularity", "id"],&["granularity", "id"])?;
        Ok(Self {
            granularity: value_decode(&entries,"granularity")?,
            id: value_decode(&entries,"id")?,
        })
    }
}

/// 🎛️ The domain-neutral controls a block preview can draw.
pub const BLOCK_LIST_PREVIEW_CONTROLS:[&str;16]=["line","paragraph","number","choice","choices","menu","toggle","slider","date","time","color","file","scale","media","signature","grid"];
/// 🎮️ The optional host events a plugin may declare it maps.
pub const BLOCK_LIST_COMMANDS:[&str;11]=["renameBlock","renameStep","removeBlocks","moveBlocks","duplicateBlocks","duplicateStep","copyBlocks","cutBlocks","pasteBlocks","addBlockAt","clipboard"];

/// 🪟️ Rows a plugin delivers before the host has asked for a range.
pub const BLOCK_LIST_WINDOW_ROWS:u32=60;

/// 🪟️ The `(offset, length)` block slice of every step inside one row range; the row space holds each step header followed by its blocks, so the cost follows the steps and never the blocks.
pub fn block_list_window_slices(block_counts:&[usize],first:usize,count:usize)->Vec<(usize,usize)> {
    let end=first.saturating_add(count);
    let mut base=0usize;
    block_counts.iter().map(|&blocks| {
        let start=base.saturating_add(1);
        base=start.saturating_add(blocks);
        let (from,to)=(first.max(start),end.min(base));
        if from<to {(from-start,to-from)} else {(0,0)}
    }).collect()
}

/// 🔒️ Admits only a text that the closed vocabulary names.
fn block_list_member(value:&str,members:&[&str])->Result<(),ValueError> {
    if members.contains(&value) {Ok(())} else {Err(ValueError::new(ValueRefusalKind::InvalidValue,format!("unknown block-list value `{value}`")))}
}

/// 🎛️ Validates one preview control through the independent Serde facet.
fn block_list_control<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<String,D::Error> {
    let value=String::deserialize(deserializer)?;
    block_list_member(&value,&BLOCK_LIST_PREVIEW_CONTROLS).map_err(|_|serde::de::Error::custom("unknown block-list preview control"))?;
    Ok(value)
}

/// 🎮️ Validates the declared command names through the independent Serde facet.
fn block_list_commands<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<Option<Vec<String>>,D::Error> {
    let values=block_list_optional::<D,Vec<String>>(deserializer)?;
    if values.iter().flatten().any(|value|!BLOCK_LIST_COMMANDS.contains(&value.as_str())) {return Err(serde::de::Error::custom("unknown block-list command"));}
    Ok(values)
}

/// ☑️ Validates a present list of nonempty ids through the independent Serde facet.
fn block_list_ids<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<Option<Vec<String>>,D::Error> {
    let values=block_list_optional::<D,Vec<String>>(deserializer)?;
    if values.iter().flatten().any(String::is_empty) {return Err(serde::de::Error::custom("block-list metadata must be nonempty"));}
    Ok(values)
}

/// 🏷️ The owned BlockListBadge scene record.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct BlockListBadge {
    #[serde(deserialize_with="block_list_text")]
    pub id: String,
    pub label: String,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub icon_id: Option<String>,
}

impl ToValue for BlockListBadge {
    fn to_value(&self)->DslValue {
        let mut entries=Vec::new();
        value_push(&mut entries,"id",&self.id);
        value_push(&mut entries,"label",&self.label);
        value_push_option(&mut entries,"iconId",&self.icon_id);
        DslValue::Object(entries)
    }
}

impl FromValue for BlockListBadge {
    fn from_value(value:DslValue)->Result<Self,ValueError> {
        let entries=value.into_object()?;
        block_list_fields(&entries,&["id", "label", "iconId"],&["id"])?;
        Ok(Self {
            id: value_decode(&entries,"id")?,
            label: value_decode(&entries,"label")?,
            icon_id: block_list_optional_value(&entries,"iconId")?,
        })
    }
}

/// 🖼️ The owned BlockListPreview scene record.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct BlockListPreview {
    #[serde(deserialize_with="block_list_control")]
    pub control: String,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub options: Option<Vec<String>>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub placeholder: Option<String>,
}

impl ToValue for BlockListPreview {
    fn to_value(&self)->DslValue {
        let mut entries=Vec::new();
        value_push(&mut entries,"control",&self.control);
        value_push_option(&mut entries,"options",&self.options);
        value_push_option(&mut entries,"placeholder",&self.placeholder);
        DslValue::Object(entries)
    }
}

impl FromValue for BlockListPreview {
    fn from_value(value:DslValue)->Result<Self,ValueError> {
        let entries=value.into_object()?;
        block_list_fields(&entries,&["control", "options", "placeholder"],&["control"])?;
        let control:String=value_decode(&entries,"control")?;
        block_list_member(&control,&BLOCK_LIST_PREVIEW_CONTROLS)?;
        Ok(Self {
            control,
            options: block_list_optional_value(&entries,"options")?,
            placeholder: block_list_optional_value(&entries,"placeholder")?,
        })
    }
}

/// 🧱️ The owned BlockListBlock scene record.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct BlockListBlock {
    #[serde(deserialize_with="block_list_text")]
    pub id: String,
    pub label: String,
    #[serde(deserialize_with="block_list_text")]
    pub kind: String,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub description: Option<String>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub target: Option<BlockListSelectionTarget>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub required: Option<bool>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub badges: Option<Vec<BlockListBadge>>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub preview: Option<BlockListPreview>,
}

impl ToValue for BlockListBlock {
    fn to_value(&self)->DslValue {
        let mut entries=Vec::new();
        value_push(&mut entries,"id",&self.id);
        value_push(&mut entries,"label",&self.label);
        value_push(&mut entries,"kind",&self.kind);
        value_push_option(&mut entries,"description",&self.description);
        value_push_option(&mut entries,"target",&self.target);
        value_push_option(&mut entries,"required",&self.required);
        value_push_option(&mut entries,"badges",&self.badges);
        value_push_option(&mut entries,"preview",&self.preview);
        DslValue::Object(entries)
    }
}

impl FromValue for BlockListBlock {
    fn from_value(value:DslValue)->Result<Self,ValueError> {
        let entries=value.into_object()?;
        block_list_fields(&entries,&["id", "label", "kind", "description", "target", "required", "badges", "preview"],&["id", "kind"])?;
        Ok(Self {
            id: value_decode(&entries,"id")?,
            label: value_decode(&entries,"label")?,
            kind: value_decode(&entries,"kind")?,
            description: block_list_optional_value(&entries,"description")?,
            target: block_list_optional_value(&entries,"target")?,
            required: block_list_optional_value(&entries,"required")?,
            badges: block_list_optional_value(&entries,"badges")?,
            preview: block_list_optional_value(&entries,"preview")?,
        })
    }
}

/// 🪜️ The owned BlockListStep scene record.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct BlockListStep {
    #[serde(deserialize_with="block_list_text")]
    pub id: String,
    pub title: String,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub description: Option<String>,
    pub blocks: Vec<BlockListBlock>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub target: Option<BlockListSelectionTarget>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub block_offset: Option<u32>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub block_count: Option<u32>,
}

impl ToValue for BlockListStep {
    fn to_value(&self)->DslValue {
        let mut entries=Vec::new();
        value_push(&mut entries,"id",&self.id);
        value_push(&mut entries,"title",&self.title);
        value_push_option(&mut entries,"description",&self.description);
        value_push(&mut entries,"blocks",&self.blocks);
        value_push_option(&mut entries,"target",&self.target);
        value_push_option(&mut entries,"blockOffset",&self.block_offset);
        value_push_option(&mut entries,"blockCount",&self.block_count);
        DslValue::Object(entries)
    }
}

impl FromValue for BlockListStep {
    fn from_value(value:DslValue)->Result<Self,ValueError> {
        let entries=value.into_object()?;
        block_list_fields(&entries,&["id", "title", "description", "blocks", "target", "blockOffset", "blockCount"],&["id"])?;
        Ok(Self {
            id: value_decode(&entries,"id")?,
            title: value_decode(&entries,"title")?,
            description: block_list_optional_value(&entries,"description")?,
            blocks: value_decode(&entries,"blocks")?,
            target: block_list_optional_value(&entries,"target")?,
            block_offset: block_list_optional_value(&entries,"blockOffset")?,
            block_count: block_list_optional_value(&entries,"blockCount")?,
        })
    }
}

/// 🎨️ The owned BlockListPaletteEntry scene record.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct BlockListPaletteEntry {
    #[serde(deserialize_with="block_list_text")]
    pub block_kind: String,
    pub label: String,
    pub icon_id: String,
    #[serde(default,deserialize_with="block_list_group",skip_serializing_if="Option::is_none")]
    pub group: Option<String>,
}

impl ToValue for BlockListPaletteEntry {
    fn to_value(&self)->DslValue {
        let mut entries=Vec::new();
        value_push(&mut entries,"blockKind",&self.block_kind);
        value_push(&mut entries,"label",&self.label);
        value_push(&mut entries,"iconId",&self.icon_id);
        value_push_option(&mut entries,"group",&self.group);
        DslValue::Object(entries)
    }
}

impl FromValue for BlockListPaletteEntry {
    fn from_value(value:DslValue)->Result<Self,ValueError> {
        let entries=value.into_object()?;
        block_list_fields(&entries,&["blockKind", "label", "iconId", "group"],&["blockKind", "group"])?;
        Ok(Self {
            block_kind: value_decode(&entries,"blockKind")?,
            label: value_decode(&entries,"label")?,
            icon_id: value_decode(&entries,"iconId")?,
            group: block_list_optional_value(&entries,"group")?,
        })
    }
}

/// 🎬️ The owned BlockListScene scene record.
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct BlockListScene {
    pub steps: Vec<BlockListStep>,
    pub palette: Vec<BlockListPaletteEntry>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub selected_id: Option<String>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub dragging_id: Option<String>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub domain_id: Option<String>,
    #[serde(default,deserialize_with="block_list_ids",skip_serializing_if="Option::is_none")]
    pub selected_ids: Option<Vec<String>>,
    #[serde(default,deserialize_with="block_list_commands",skip_serializing_if="Option::is_none")]
    pub commands: Option<Vec<String>>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub row_extent: Option<u32>,
    #[serde(default,deserialize_with="block_list_optional",skip_serializing_if="Option::is_none")]
    pub selected_count: Option<u32>,
}

impl ToValue for BlockListScene {
    fn to_value(&self)->DslValue {
        let mut entries=Vec::new();
        value_push(&mut entries,"steps",&self.steps);
        value_push(&mut entries,"palette",&self.palette);
        value_push_option(&mut entries,"selectedId",&self.selected_id);
        value_push_option(&mut entries,"draggingId",&self.dragging_id);
        value_push_option(&mut entries,"domainId",&self.domain_id);
        value_push_option(&mut entries,"selectedIds",&self.selected_ids);
        value_push_option(&mut entries,"commands",&self.commands);
        value_push_option(&mut entries,"rowExtent",&self.row_extent);
        value_push_option(&mut entries,"selectedCount",&self.selected_count);
        DslValue::Object(entries)
    }
}

impl FromValue for BlockListScene {
    fn from_value(value:DslValue)->Result<Self,ValueError> {
        let entries=value.into_object()?;
        block_list_fields(&entries,&["steps", "palette", "selectedId", "draggingId", "domainId", "selectedIds", "commands", "rowExtent", "selectedCount"],&[])?;
        let selected_ids:Option<Vec<String>>=block_list_optional_value(&entries,"selectedIds")?;
        if selected_ids.iter().flatten().any(String::is_empty) {return Err(ValueError::new(ValueRefusalKind::InvalidValue,"empty block-list field `selectedIds`".to_string()));}
        let commands:Option<Vec<String>>=block_list_optional_value(&entries,"commands")?;
        for command in commands.iter().flatten() {block_list_member(command,&BLOCK_LIST_COMMANDS)?;}
        Ok(Self {
            steps: value_decode(&entries,"steps")?,
            palette: value_decode(&entries,"palette")?,
            selected_id: block_list_optional_value(&entries,"selectedId")?,
            dragging_id: block_list_optional_value(&entries,"draggingId")?,
            domain_id: block_list_optional_value(&entries,"domainId")?,
            selected_ids,
            commands,
            row_extent: block_list_optional_value(&entries,"rowExtent")?,
            selected_count: block_list_optional_value(&entries,"selectedCount")?,
        })
    }
}

impl SceneDoc for BlockListScene { const SCHEMA: &'static str="block-list@1"; }
