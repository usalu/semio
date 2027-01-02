//! 🧾️ Reads one retained native staged body without copying its resident commands.
use super::*;
use semio_framework::action_staging::{StagedFormToken,STAGED_FORM_STATUS_EXTENSION};
use ui_contract::{staged_form_status_metadata,Component,ContainerRole,UiDocumentLease,UiDocumentRootIdentity,UiNodeId,UiRevision,UiValue,UiPageValue,UiValueArena,UI_VALUE_NONE,ui_value_arena_registry,STAGED_FORM_ROOT_KEY};

/// 🪪️ A display receipt for one exact retained body; it never authorizes a commit.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NativeStagedBody {
    pub owner:UiDocumentRootIdentity,
    pub generation:u64,
    pub revision:UiRevision,
    pub root:UiNodeId,
    pub status:UiNodeId,
    pub ready:bool,
}

fn object<'a>(arena: &'a UiValueArena, value: &UiValue, keys: &[&str], mut visit: impl FnMut(&str, &'a UiValue) -> bool) -> bool {
    let UiValue::Map(map) = value else { return false };
    let Some(handle) = map.handle else { return false };
    let Some((mut next, length)) = arena.borrowed_collection(handle) else { return false };
    if map.len() != keys.len() || length != keys.len() { return false; }
    let mut seen = 0u32;
    for _ in keys {
        let Some((page, UiPageValue::Map(key, value))) = arena.borrowed_page(handle, next) else { return false };
        let Some(index) = keys.iter().position(|name| *name == key.as_str()) else { return false };
        let Some(bit) = 1u32.checked_shl(index as u32) else { return false };
        if seen & bit != 0 || !visit(keys[index], value) { return false; }
        seen |= bit;
        next = page;
    }
    next == UI_VALUE_NONE
}

fn list(arena: &UiValueArena, value: &UiValue, maximum: usize, mut visit: impl FnMut(&UiValue) -> bool) -> Option<usize> {
    let UiValue::List(list) = value else { return None };
    if list.len() > maximum { return None; }
    let Some(handle) = list.handle else { return (list.len() == 0).then_some(0) };
    let (mut next, length) = arena.borrowed_collection(handle)?;
    if length != list.len() { return None; }
    for _ in 0..length {
        let (page, UiPageValue::List(value)) = arena.borrowed_page(handle, next)? else { return None };
        if !visit(value) { return None; }
        next = page;
    }
    (next == UI_VALUE_NONE).then_some(length)
}
fn text(value:&UiValue)->Option<&str>{if let UiValue::Text(value)=value{Some(value.as_str())}else{None}}
fn decimal(value:&UiValue)->Option<u64>{
    let value=text(value)?;
    if value.is_empty()||value.len()>20||(value.len()>1&&value.starts_with('0'))||!value.bytes().all(|byte|byte.is_ascii_digit()){return None}
    value.parse().ok()
}
fn token(arena: &UiValueArena, value: &UiValue, issued: &StagedFormToken) -> bool {
    object(arena, value, &["action", "generation", "revision", "window"], |key, value| text(value) == Some(match key {
        "action" => issued.action.as_str(),
        "generation" => issued.generation.as_str(),
        "revision" => issued.revision.as_str(),
        "window" => issued.window.as_str(),
        _ => return false,
    }))
}

fn diagnostic(arena: &UiValueArena, value: &UiValue) -> bool {
    object(arena, value, &["path", "code", "label"], |key, value| match key {
        "path" => list(arena, value, 64, |item| text(item).is_some_and(|value| !value.is_empty())).is_some(),
        "code" => text(value).is_some(),
        "label" => object(arena, value, &["en", "de"], |_, item| text(item).is_some()),
        _ => false,
    })
}

pub(super) fn status_arguments<'a>(arena: &'a UiValueArena, value: &UiValue, issued: &StagedFormToken, validate_diagnostics: bool) -> Option<Option<&'a UiValue>> {
    let (mut ready, mut arguments, mut count, mut offset, mut total) = (None, None, None, None, None);
    if !object(arena, value, &["token", "ready", "commitArgs", "diagnostics", "diagnosticOffset", "diagnosticTotal"], |key, value| {
        match (key, value) {
            ("token", value) => return token(arena, value, issued),
            ("ready", UiValue::Bool(value)) => ready = Some(*value),
            ("commitArgs", UiValue::Null) => arguments = Some(None),
            ("commitArgs", UiValue::Map(_)) => arguments = Some(Some(value)),
            ("diagnostics", UiValue::List(items)) if items.len() <= 16 => {
                count = if validate_diagnostics { list(arena, value, 16, |row| diagnostic(arena, row)) } else { Some(items.len()) };
            }
            ("diagnosticOffset", value) => offset = decimal(value),
            ("diagnosticTotal", value) => total = decimal(value),
            _ => return false,
        }
        true
    }) { return None; }
    let arguments = arguments?;
    let end = offset?.checked_add(count? as u64)?;
    (ready? == arguments.is_some() && end <= total?).then_some(arguments)
}

/// 🔎️ Borrows the exact rooted staged form and its one token-matched status from the retained lease.
pub fn inspect_native_staged_body(document:&UiDocumentLease,surface:&str,issued:&StagedFormToken)->Result<NativeStagedBody,&'static str>{
    if surface.is_empty()||!issued.admitted(){return Err("staging.owner")}
    let owner=document.root_identity().ok_or("staging.retired")?;
    let read=document.try_read().map_err(|_|"staging.unavailable")?;
    let header=read.header().map_err(|_|"staging.unavailable")?;
    if header.surface.as_ref()!=surface{return Err("staging.surface")}
    if read.len()!=header.node_count||read.is_empty(){return Err("staging.body")}
    let mut nodes=std::collections::HashMap::with_capacity(read.len());
    for ordinal in 0..read.len(){let node=read.node_at(ordinal).ok_or("staging.body")?;if nodes.insert(node.id,ordinal).is_some(){return Err("staging.body")}}
    let root=read.node_at(*nodes.get(&header.root).ok_or("staging.body")?).ok_or("staging.body")?;
    if root.key.as_str()!=STAGED_FORM_ROOT_KEY||!matches!(&root.component,Component::Container(value) if value.role==ContainerRole::Form){return Err("staging.body")}
    let mut stack=vec![header.root];let mut found=None;
    while let Some(id)=stack.pop(){
        let node=read.node_at(nodes.remove(&id).ok_or("staging.body")?).ok_or("staging.body")?;
        if let Component::Extension(extension)=&node.component{
            if extension.extension.as_str()==STAGED_FORM_STATUS_EXTENSION{
                let metadata=staged_form_status_metadata(root,node).ok_or("staging.status")?;
                let arena = ui_value_arena_registry().borrow().map_err(|_| "staging.unavailable")?.ok_or("staging.unavailable")?;
                let ready = status_arguments(&arena, metadata, issued, true).ok_or("staging.status")?.is_some();
                if found.replace((id,ready)).is_some(){return Err("staging.status")}
            }
        }
        stack.extend(node.children.iter().copied());
    }
    if !nodes.is_empty(){return Err("staging.body")}
    let(status,ready)=found.ok_or("staging.status")?;
    Ok(NativeStagedBody{owner,generation:header.generation,revision:header.revision,root:header.root,status,ready})
}

#[cfg(test)]
mod tests{
    use super::*;
    use ui_contract::{ContainerProps,ExtensionProps,UiDocumentAssemblyIdentity,UiNodeRecord,UiText};
    fn retire(mut lease:UiDocumentLease){for _ in 0..100_000{if lease.terminal_is_empty(){return}lease.close_step_with_grant(1024,32768).unwrap();}panic!("staged document did not retire")}
    fn lease(value:&serde_json::Value,count:usize,key:&str)->UiDocumentLease{
        let mut root=UiNodeRecord::with_component(UiNodeId(1),UiText::try_from_str(STAGED_FORM_ROOT_KEY).unwrap(),Component::Container(ContainerProps{role:ContainerRole::Form,label:None,description:None,required:None,error:None,default_open:None,drop_overlay:None}));
        let mut nodes=Vec::new();
        for index in 0..count{root.children.try_push(UiNodeId(index as u64+2)).unwrap();}
        nodes.push(root);
        for index in 0..count{
            let extension=ExtensionProps{extension:UiText::try_from_str(STAGED_FORM_STATUS_EXTENSION).unwrap(),props:serde_json::from_value(value.clone()).unwrap()};
            nodes.push(UiNodeRecord::with_component(UiNodeId(index as u64+2),UiText::try_from_str(if index==0 { key } else { "duplicate.status" }).unwrap(),Component::Extension(extension)));
        }
        let identity=UiDocumentAssemblyIdentity{generation:3,revision:UiRevision(5),root:Some(UiNodeId(1)),layout_epoch:0};
        UiDocumentLease::try_publish(ui_contract::SurfaceId::try_from("ifc-form").unwrap(),identity,nodes).unwrap()
    }
    #[test]
    fn retained_status_defers_under_value_arena_contention_and_can_retry() {
        let _arena = ui_contract::testkit::UiArenaFixture::new();
        let data: serde_json::Value = serde_json::from_str(include_str!("staged-status-cases.json")).unwrap();
        let token: StagedFormToken = serde_json::from_value(data["token"].clone()).unwrap();
        let row = data["cases"].as_array().unwrap().iter().find(|row| row["ready"].as_bool() == Some(true)).unwrap();
        let document = lease(&row["status"], 1, ui_contract::STAGED_FORM_STATUS_KEY);
        for case in data["arena"].as_array().unwrap() {
            let loan = case["busy"].as_bool().unwrap().then(|| ui_value_arena_registry().borrow().unwrap().unwrap());
            let actual = inspect_native_staged_body(&document, "ifc-form", &token);
            let result = match actual {
                Ok(body) if body.ready => "ready",
                Ok(_) => "blocked",
                Err(fault) => fault,
            };
            assert_eq!(result, case["inspection"].as_str().unwrap(), "{}", case["id"]);
            drop(loan);
        }
        retire(document);
    }

    #[test]
    fn retained_status_is_unique_scoped_and_token_matched(){
        let _arena=ui_contract::testkit::UiArenaFixture::new();
        let data:serde_json::Value=serde_json::from_str(include_str!("staged-status-cases.json")).unwrap();
        let token:StagedFormToken=serde_json::from_value(data["token"].clone()).unwrap();
        for row in data["cases"].as_array().unwrap(){
            let document=lease(&row["status"],1,ui_contract::STAGED_FORM_STATUS_KEY);
            let actual=inspect_native_staged_body(&document,"ifc-form",&token);
            assert_eq!(actual.is_ok(),row["accept"].as_bool().unwrap(),"{}",row["id"]);
            if let Ok(receipt)=actual{assert_eq!(Some(receipt.ready),row["ready"].as_bool());assert_eq!(receipt.root,UiNodeId(1));assert_eq!(receipt.status,UiNodeId(2));assert_eq!(receipt.owner,document.root_identity().unwrap());}
            assert!(inspect_native_staged_body(&document,"foreign",&token).is_err());
            retire(document);
        }
        for (count,key) in [(0,ui_contract::STAGED_FORM_STATUS_KEY),(2,ui_contract::STAGED_FORM_STATUS_KEY),(1,"foreign.status")]{let document=lease(&data["cases"][0]["status"],count,key);assert!(inspect_native_staged_body(&document,"ifc-form",&token).is_err());retire(document);}
    }
}
