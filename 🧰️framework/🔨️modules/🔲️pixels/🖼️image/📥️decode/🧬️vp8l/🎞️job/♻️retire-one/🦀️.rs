//! ♻️ Single-item retirement for WebP-owned trivial buffers and cold inline slots.
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
#[derive(Clone,Copy)]
pub(crate) struct Quote{pub copy:usize,pub release:usize,pub work:u64}
pub(crate) fn vector<T:Copy>(v:&Vec<T>)->Quote{Quote{copy:size_of::<Vec<T>>(),release:v.capacity()*size_of::<T>(),work:1}}
pub(crate) fn option_vector<T:Copy>(v:&Option<Vec<T>>)->Quote{Quote{copy:size_of::<Option<Vec<T>>>(),release:v.as_ref().map_or(0,|v|v.capacity()*size_of::<T>()),work:1}}
pub(crate) fn inline<T>(_:&Option<T>)->Quote{let copy=size_of::<Option<T>>();Quote{copy,release:0,work:copy.max(1) as u64}}
pub(crate) fn admits(q:Quote,effect:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{let g=effect.grant();Ok(g.maximum_items>=1&&g.maximum_copy_bytes>=q.copy&&g.maximum_release_bytes>=q.release&&g.maximum_depth>=1&&effect.remaining_work_units()?>=q.work)}
pub(crate) fn release_vec<T:Copy>(v:&mut Vec<T>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let q=vector(v);if !admits(q,effect)?||!effect.performed(q.work)?{return Ok(None);}drop(std::mem::take(v));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:q.copy,released_bytes:q.release,..Default::default()}))}
pub(crate) fn release_option_vec<T:Copy>(v:&mut Option<Vec<T>>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let q=option_vector(v);if !admits(q,effect)?||!effect.performed(q.work)?{return Ok(None);}drop(v.take());Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:q.copy,released_bytes:q.release,..Default::default()}))}
pub(crate) fn release_inline<T>(v:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let q=inline(v);if !admits(q,effect)?||!effect.performed(q.work)?{return Ok(None);}drop(v.take());Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:q.copy,..Default::default()}))}
