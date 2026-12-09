//! 🪪️ Retains the exact packed owner and global fragments of a single current project.

use super::{fragment,read_head,reserved_visit,CatalogueHead,GraphGenerationFiles,HeadError,Visit};
use semio_framework_io_base64::base64_standard_encode;
use serde_json::{json,Value};

pub(super) fn read_current(files:&GraphGenerationFiles<'_>,identity:&str,implementation:&str,name:&str,limit:u64,cancelled:&dyn Fn()->bool) -> Result<(CatalogueHead,Value),HeadError> {
    let mut visit=reserved_visit(files);
    let head=read_head(identity,implementation,cancelled,&mut visit)?;
    let fragments=read_fragments(&head,name,limit,cancelled,&mut visit)?;
    Ok((head,fragments))
}

pub(super) fn read_members(files:&GraphGenerationFiles<'_>,identity:&str,anchor:&str,expected:&str,names:&[&str],limit:u64,transfer_limit:usize,cancelled:&dyn Fn()->bool) -> Result<(CatalogueHead,Value),HeadError> {
    let mut visit=reserved_visit(files);
    let head=read_head(identity,"",cancelled,&mut visit)?;
    require_head(&head,expected,cancelled)?;
    paths(&head,anchor)?;
    let members=read_member_batch(&head,names,limit,transfer_limit,cancelled,&mut visit)?;
    Ok((head,members))
}

fn read_member_batch(head:&CatalogueHead,names:&[&str],limit:u64,transfer_limit:usize,cancelled:&dyn Fn()->bool,visit:&mut Visit<'_>) -> Result<Value,HeadError> {
    let mut remainder=transfer_limit;
    let mut values=Vec::with_capacity(names.len());
    for name in names {
        if cancelled() { return Err(HeadError::Cancelled); }
        let (root,member,_)=paths(head,name)?;
        let payload=packed(visit,member,limit.min((remainder/4*3) as u64),cancelled)?;
        remainder=remainder.checked_sub(payload["base64"].as_str().ok_or(HeadError::Corrupt)?.len()).ok_or_else(||crate::unsupported("payload-bounds"))?;
        values.push(json!({"name":name,"root":root,"member":payload}));
    }
    Ok(Value::Array(values))
}

pub(super) fn attest_current(files:&GraphGenerationFiles<'_>,identity:&str,implementation:&str,name:&str,expected:&str,names:&[&str],limit:u64,cancelled:&dyn Fn()->bool) -> Result<CatalogueHead,HeadError> {
    let mut visit=reserved_visit(files);
    let head=read_head(identity,implementation,cancelled,&mut visit)?;
    attest_fragments(&head,name,expected,names,limit,cancelled,&mut visit)?;
    Ok(head)
}

pub(super) fn paths<'a>(head:&'a CatalogueHead,name:&str) -> Result<(&'a str,&'a str,&'a str),HeadError> {
    let manifest=&head.document;
    let owner=manifest["owners"].get(name).ok_or_else(||crate::unsupported("project-unknown"))?;
    if owner["kind"]!="project" { return Err(crate::unsupported("not-a-project-owner")); }
    Ok((owner["root"].as_str().ok_or(HeadError::Corrupt)?,
        owner["fragment"].as_str().ok_or(HeadError::Corrupt)?,
        manifest["global"].as_str().ok_or(HeadError::Corrupt)?))
}

fn read_fragments(head:&CatalogueHead,name:&str,limit:u64,cancelled:&dyn Fn()->bool,visit:&mut Visit<'_>) -> Result<Value,HeadError> {
    if cancelled() { return Err(HeadError::Cancelled); }
    let (root,member,global)=paths(head,name)?;
    let member=packed(visit,member,limit,cancelled)?;
    let global=packed(visit,global,limit,cancelled)?;
    let membership=head.document["membership"].as_str().ok_or(HeadError::Corrupt)?;
    Ok(json!({"root":root,"membership":membership,"member":member,"global":global}))
}

pub(super) fn require_head(head:&CatalogueHead,expected:&str,cancelled:&dyn Fn()->bool) -> Result<(),HeadError> {
    if cancelled() { return Err(HeadError::Cancelled); }
    if head.digest!=expected { return Err(HeadError::Changed); }
    Ok(())
}

fn attest_fragments(head:&CatalogueHead,name:&str,expected:&str,names:&[&str],limit:u64,cancelled:&dyn Fn()->bool,visit:&mut Visit<'_>) -> Result<(),HeadError> {
    require_head(head,expected,cancelled)?;
    let (_,member,global)=paths(head,name)?;
    let mut digests=std::collections::BTreeSet::from([member,global]);
    for name in names { digests.insert(paths(head,name)?.1); }
    for digest in digests {
        if cancelled() { return Err(HeadError::Cancelled); }
        fragment(visit,digest,limit,HeadError::Corrupt,&mut |_|())?;
    }
    if cancelled() { return Err(HeadError::Cancelled); }
    Ok(())
}

fn packed(visit:&mut Visit<'_>,digest:&str,limit:u64,cancelled:&dyn Fn()->bool) -> Result<Value,HeadError> {
    let mut data=Vec::new();
    fragment(visit,digest,limit,HeadError::Corrupt,&mut |chunk|data.extend_from_slice(chunk))?;
    if cancelled() { return Err(HeadError::Cancelled); }
    Ok(json!({"sha256":digest,"base64":base64_standard_encode(data)}))
}

#[cfg(test)]
#[path = "🧪️tests/project-source.rs"]
mod tests;
