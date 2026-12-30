//! 🧭️ Detached PDF page inspector ingress authority model.
#[derive(Debug,PartialEq,Eq)]
pub struct Owner<'a> { pub plugin:&'a str, pub app:&'a str, pub controller:&'a str, pub window:&'a str, pub instance:u32, pub document:&'a str, pub revision:&'a str, pub artifact_generation:u64, pub transient_generation:u64 }
#[derive(Debug,PartialEq,Eq)]
pub struct Target<'a> { pub page:u32, pub action:&'a str, pub field:&'a str, pub object:&'a str }

fn decimal(value:&str)->Option<u64> { if value.is_empty() || (value.len()>1 && value.starts_with('0')) || !value.bytes().all(|b|b.is_ascii_digit()) { return None; } value.parse().ok() }
fn text<'a>(fields:&[(&'a str,&'a str)],key:&str)->Option<&'a str> { let mut values=fields.iter().filter(|(k,_)|*k==key).map(|(_,v)|*v);let value=values.next()?;if values.next().is_some(){None}else{Some(value)} }
fn allowed(target:&Target<'_>)->bool {
    if target.page==0 { return false; }
    match (target.action,target.field,target.object) {
        ("set-page-size","width"|"height","") | ("set-page-rotation"|"set-page-user-unit","x","") => true,
        ("set-page-extra","text","box.media"|"box.crop"|"box.bleed"|"box.trim"|"box.art") => true,
        _ => false,
    }
}
/// 🔐️ Checks the complete reserved metadata map against a host-captured owner and action target.
pub fn admit(fields:&[(&str,&str)],owner:&Owner<'_>,target:&Target<'_>)->bool {
    const KEYS:[&str;12]=["version","plugin","app","controller","window","instance","document","revision","artifactGeneration","transientGeneration","page","target"];
    if fields.len()!=KEYS.len() || fields.iter().any(|(key,_)|!KEYS.contains(key)) || !allowed(target) { return false; }
    let Some(version)=text(fields,"version") else{return false};
    let Some(plugin)=text(fields,"plugin") else{return false};let Some(app)=text(fields,"app") else{return false};
    let Some(controller)=text(fields,"controller") else{return false};let Some(window)=text(fields,"window") else{return false};
    let Some(document)=text(fields,"document") else{return false};let Some(revision)=text(fields,"revision") else{return false};
    let Some(instance)=text(fields,"instance").and_then(decimal) else{return false};
    let Some(artifact)=text(fields,"artifactGeneration").and_then(decimal) else{return false};let Some(transient)=text(fields,"transientGeneration").and_then(decimal) else{return false};
    let Some(page)=text(fields,"page").and_then(decimal) else{return false};let Some(binding)=text(fields,"target") else{return false};
    if plugin.is_empty()||plugin.len()>256||app.is_empty()||app.len()>256||controller.is_empty()||controller.len()>256||window.is_empty()||window.len()>512||document.is_empty()||document.len()>512||revision.len()!=64||!revision.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)) {return false;}
    let expected=format!("{}/{}/{}",target.action,target.field,target.object);
    version=="1" && plugin==owner.plugin && app==owner.app && controller==owner.controller && window==owner.window && instance==u64::from(owner.instance) && document==owner.document && revision==owner.revision && artifact==owner.artifact_generation && transient==owner.transient_generation && page==u64::from(target.page) && binding==expected
}
