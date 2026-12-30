//! 🫳️ Borrowed Pack fields of the actual glTF snapshot and its resolved buffer owners.
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_framework_dsl_record::{BorrowedDslRecord,DslField,native_encoding::{FieldProjectionSource,FieldProjectionView,projection_path_error}};
use semio_framework_value::ValueError;
use super::Snapshot;

/// 🫳️ Projects only actual snapshot owners; unsupported nested custom fields refuse their path.
pub struct SnapshotSource<'a>(pub &'a GltfSnapshot);
impl SnapshotSource<'_>{
    /// 📐️ Returns the same declared borrowed schema used by the snapshot Pack wire.
    pub fn record_spec()->semio_framework_dsl_record::BorrowedRecordSpec{Snapshot::RECORD}
}
/// 🫳️ Reborrows one actual snapshot field without extending the source wrapper lifetime.
pub(super) fn project<'a>(snapshot:&'a GltfSnapshot,path:&[usize])->Result<FieldProjectionView<'a>,ValueError>{
    let Some((&field,tail))=path.split_first()else{return Ok(FieldProjectionView::Record(&[0,1,2,3]))};
    match field{
        0=>DslField::projection_view(&snapshot.schema,tail),
        1=>DslField::projection_view(&snapshot.document,tail),
        2=>match tail{
            []=>Ok(FieldProjectionView::List(snapshot.buffers.len())),
            [index] if *index<snapshot.buffers.len()=>Ok(FieldProjectionView::Record(&[0])),
            [index,0]=>Ok(FieldProjectionView::Bytes(snapshot.buffers.get(*index).ok_or_else(projection_path_error)?)),
            _=>Err(projection_path_error()),
        },
        3=>DslField::projection_view(&snapshot.source_form,tail),
        _=>Err(projection_path_error()),
    }
}
impl FieldProjectionSource for SnapshotSource<'_>{
    fn projection_identity(&self)->usize{self.0 as *const GltfSnapshot as usize}
    fn projection_view(&self,path:&[usize])->Result<FieldProjectionView<'_>,ValueError>{project(self.0,path)}
    fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{
        match path.split_first(){Some((1,tail))=>DslField::projection_key(&self.0.document,tail,index),_=>Err(projection_path_error())}
    }
}

#[cfg(test)]
#[path="borrowed-project-tests.rs"]
mod tests;

#[cfg(test)]
#[path="borrowed-json-index.rs"]
mod json_index;

#[cfg(test)]
#[path="borrowed-json-path.rs"]
mod json_path;

#[cfg(test)]
#[path="borrowed-json-roots.rs"]
mod json_roots;

#[cfg(test)]
#[path="borrowed-json-alias-index.rs"]
mod json_alias_index;

#[cfg(test)]
#[path="borrowed-snapshot-selected.rs"]
mod snapshot_selected;
