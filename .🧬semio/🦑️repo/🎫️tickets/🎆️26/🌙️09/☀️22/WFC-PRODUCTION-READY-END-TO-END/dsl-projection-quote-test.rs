#![allow(dead_code)]
extern crate self as semio_framework_value;
#[derive(Debug,Clone,PartialEq,Eq)] pub struct ValueError(pub ValueRefusalKind,pub &'static str);
#[derive(Debug,Clone,PartialEq,Eq)] pub enum ValueRefusalKind { InvariantViolated, WorkLimit, UnsupportedOwner }
impl ValueError { pub fn literal(kind:ValueRefusalKind,message:&'static str)->Self{Self(kind,message)} }
pub trait DslField { fn projection_work_bound(path:&[usize])->Result<u64,ValueError>; fn projection_key_work_bound(path:&[usize],index:usize)->Result<u64,ValueError>; }
mod encoding {
 use super::{DslField,ValueError};
 pub fn projection_path_error()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"retained field projection source path changed")}
 #[path="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/📐️work/🦀️.rs"] pub mod work;
}
struct Leaf;
impl DslField for Leaf {fn projection_work_bound(path:&[usize])->Result<u64,ValueError>{encoding::work::leaf_projection_work_bound(path)} fn projection_key_work_bound(_: &[usize],_:usize)->Result<u64,ValueError>{Err(encoding::projection_path_error())}}
#[test] fn quote_paths_and_arithmetic(){use encoding::work::*; assert_eq!(leaf_projection_work_bound(&[]),Ok(1));assert_eq!(leaf_projection_work_bound(&[0]),Err(encoding::projection_path_error()));assert_eq!(ordinal_projection_work_bound(3,65),Ok(260));assert_eq!(ordinal_projection_work_bound(2,16),Ok(48));assert_eq!(ordinal_projection_work_bound(usize::MAX,65).is_err(),usize::BITS==64);assert!(add_projection_work_bound(u64::MAX,Ok(1)).is_err());assert_eq!(sequence_projection_work_bound::<Leaf>(&[3],1),Ok(2));assert_eq!(sequence_key_work_bound::<Leaf>(&[],0,1),Err(encoding::projection_path_error()));assert_eq!(maximum_projection_work_bound([Err(encoding::projection_path_error()),Ok(4),Ok(2)]),Ok(4));let unknown=ValueError::literal(ValueRefusalKind::UnsupportedOwner,"unknown");assert_eq!(maximum_projection_work_bound([Err(unknown.clone()),Ok(4)]),Err(unknown));assert_eq!(maximum_projection_work_bound([Err(encoding::projection_path_error())]),Err(encoding::projection_path_error()));}
