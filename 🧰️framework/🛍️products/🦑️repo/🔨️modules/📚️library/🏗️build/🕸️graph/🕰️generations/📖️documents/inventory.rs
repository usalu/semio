//! 📋️ Verifies exact compacted input leaves under the current Graph Store read.

use super::{read_error,read_head,reserved_visit,CatalogueHead,GraphGenerationFiles,HeadError,JsonValue};
use semio_framework_hash::{hex_lower,Sha256};
use semio_framework_io_base64::base64_standard_encode;
use semio_framework_repo_cache_custody::GraphInputInventory;
use serde_json::{json,Value};

#[derive(Clone,Copy)]
pub(super) struct InventoryRef<'a> {
    namespace: GraphInputInventory,
    digest: &'a str,
}

pub(super) fn references(value:&JsonValue, maximum:usize) -> Result<Vec<InventoryRef<'_>>,i32> {
    let rows=value.as_array().into_iter().flatten();
    let mut result=Vec::new();
    for row in rows {
        let directory=row["namespace"].as_str().ok_or(2)?;
        let namespace=[GraphInputInventory::Source,GraphInputInventory::CargoLock].into_iter()
            .find(|kind|kind.directory()==directory).ok_or(2)?;
        let digest=row["digest"].as_str().ok_or(2)?;
        if result.len()==maximum { return Err(2); }
        result.push(InventoryRef{namespace,digest});
    }
    Ok(result)
}

#[derive(Clone,Copy)]
pub(super) struct Limits {
    pub leaf:u64,
    pub total:u64,
}

pub(super) fn read_current(files:&GraphGenerationFiles<'_>,identity:&str,anchor:&str,expected:&str,inputs:&[InventoryRef<'_>],limits:Limits,cancelled:&dyn Fn()->bool) -> Result<(CatalogueHead,Value),HeadError> {
    let head=read_head(identity,"",cancelled,&mut reserved_visit(files))?;
    super::project::require_head(&head,expected,cancelled)?;
    super::project::paths(&head,anchor)?;
    let bytes=read_verified(inputs,limits,cancelled,&mut reserved_inventory(files),true)?;
    let sources=inputs.iter().zip(bytes).map(|(input,bytes)|json!({
        "namespace":input.namespace.directory(),"digest":input.digest,"base64":base64_standard_encode(bytes),
    })).collect();
    Ok((head,Value::Array(sources)))
}

pub(super) fn recheck(files:&GraphGenerationFiles<'_>,inputs:&[InventoryRef<'_>],limits:Limits,cancelled:&dyn Fn()->bool) -> Result<(),HeadError> {
    read_verified(inputs,limits,cancelled,&mut reserved_inventory(files),false).map(|_|())
}

type Visit<'a>=dyn FnMut(InventoryRef<'_>,u64,&mut dyn FnMut(&[u8]))->Result<bool,HeadError>+'a;

fn reserved_inventory<'a>(files:&'a GraphGenerationFiles<'_>) -> impl FnMut(InventoryRef<'_>,u64,&mut dyn FnMut(&[u8]))->Result<bool,HeadError>+'a {
    |input,maximum,visit|files.visit_input_inventory(input.namespace,input.digest,maximum,visit).map_err(read_error)
}

fn read_verified(inputs:&[InventoryRef<'_>],limits:Limits,cancelled:&dyn Fn()->bool,visit:&mut Visit<'_>,retain:bool) -> Result<Vec<Vec<u8>>,HeadError> {
    let mut remainder=limits.total;
    let mut result=Vec::new();
    for &input in inputs {
        if cancelled() { return Err(HeadError::Cancelled); }
        let mut hash=Sha256::new();
        let mut bytes=Vec::new();
        let mut length=0u64;
        let found=visit(input,limits.leaf.min(remainder),&mut |chunk|{
            hash.update(chunk);
            length+=chunk.len() as u64;
            if retain { bytes.extend_from_slice(chunk); }
        })?;
        if !found { return Err(HeadError::Incomplete); }
        if length==0||hex_lower(&hash.finalize())!=input.digest { return Err(HeadError::Corrupt); }
        remainder=remainder.checked_sub(length).ok_or_else(||crate::unsupported("inventory-bounds"))?;
        if retain { result.push(bytes); }
    }
    if cancelled() { return Err(HeadError::Cancelled); }
    Ok(result)
}

#[cfg(test)]
#[path = "🧪️tests/project-inventory.rs"]
mod tests;
