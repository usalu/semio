//! 🧪️ Laws of the catalog resource reader: the decoded declarations equal the language-neutral JSON under third-party `serde_json`, and hostile resources are refused.
use super::pack::{decode_catalog_pack,CatalogPackError};
use super::{IfcAttributeDeclaration,IfcCatalog,IfcTypeExpression};
#[path="⚖️law/🦀️.rs"]mod law;
use law::assert_catalog_matches_json;
const MINIMAL_JSON:&str=include_str!("🧫️fixtures/minimal/🔣️.json");
const MINIMAL_PACK:&[u8]=include_bytes!("🧫️fixtures/minimal/catalog.ifcpack");
#[test]
fn minimal_resource_decodes_to_the_neutral_json(){assert_catalog_matches_json(&decode_catalog_pack(MINIMAL_PACK).unwrap(),MINIMAL_JSON);}
#[test]
fn minimal_resource_keeps_expression_domains(){let catalog=decode_catalog_pack(MINIMAL_PACK).unwrap();let points=&catalog.entities["IFCLEAF"].attributes[0].type_expr;assert_eq!((points.kind.as_str(),points.lower,points.upper,points.unique,points.optional),("aggregate",Some(2),None,true,true));assert_eq!(catalog.types["IFCKIND"].members,["A","ÄB"]);}
#[test]
fn truncated_streams_are_refused(){for cut in [0,1,8,MINIMAL_PACK.len()/2,MINIMAL_PACK.len()-1]{assert!(matches!(decode_catalog_pack(&MINIMAL_PACK[..cut]),Err(CatalogPackError::Inflate(_)|CatalogPackError::Truncated|CatalogPackError::Magic)),"{cut}");}}
#[test]
fn foreign_payloads_are_refused(){let stored=|payload:&[u8]|{let length=payload.len() as u16;let mut raw=vec![1u8];raw.extend(length.to_le_bytes());raw.extend((!length).to_le_bytes());raw.extend(payload);raw};
assert_eq!(decode_catalog_pack(&stored(b"NOPE\x01")),Err(CatalogPackError::Magic));
assert_eq!(decode_catalog_pack(&stored(b"IFCP\x01")),Err(CatalogPackError::Truncated));
assert_eq!(decode_catalog_pack(&stored(b"IFCP\x01\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\x01")),Err(CatalogPackError::Overflow));
let mut empty=b"IFCP\x01".to_vec();empty.extend([0,0,0]);
for _ in 0..5{empty.push(0);}
assert!(decode_catalog_pack(&stored(&empty)).is_err());}
