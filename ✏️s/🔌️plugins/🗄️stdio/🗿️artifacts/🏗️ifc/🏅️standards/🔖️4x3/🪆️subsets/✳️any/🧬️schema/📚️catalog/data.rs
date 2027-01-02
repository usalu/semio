//! 📚️ The normative IFC declarations, decoded once from the committed `catalog.ifcpack`.
use semio_s_artifact_stdio_ifc_declarations::{embedded_catalog,IfcCatalog};
use std::sync::OnceLock;
#[path="root-name-roles.rs"]
mod root_name_roles;
static CATALOG:OnceLock<IfcCatalog>=OnceLock::new();
/// 📖 Resolve the complete retained catalog once, from the embedded catalog resource.
pub fn catalog()->&'static IfcCatalog{CATALOG.get_or_init(build_catalog)}
/// 🧊 Borrow the catalog only when it already exists, so a retained request never causes cold heap construction.
pub fn cached_catalog()->Option<&'static IfcCatalog>{CATALOG.get()}
/// 🧬️ Resolve a generated concrete IfcRoot Name slot without initializing the catalog.
pub fn root_name_role(name:&str)->Option<usize>{
 if name.len()>128||!name.is_ascii(){return None}
 let mut key=[0u8;128];for(slot,byte)in key.iter_mut().zip(name.bytes()){*slot=byte.to_ascii_uppercase();}
 root_name_roles::ROOT_NAME_ROLES.binary_search_by(|(id,_)|id.as_bytes().cmp(&key[..name.len()])).ok().map(|index|root_name_roles::ROOT_NAME_ROLES[index].1)
}
fn build_catalog()->IfcCatalog{embedded_catalog(include_bytes!("catalog.ifcpack"))}

#[cfg(test)]
mod tests{
 use super::root_name_role;
 #[test]
 fn concrete_root_name_roles_are_bounded_and_case_insensitive(){
  for name in ["IFCWALL","ifcslab","IfcDoor","IFCPROJECT"]{assert_eq!(root_name_role(name),Some(2));}
  for name in ["IFCROOT","IFCCARTESIANPOINT","IFCUNKNOWN","IFCWALLé",""]{assert_eq!(root_name_role(name),None);}
  assert_eq!(root_name_role(&"A".repeat(129)),None);
 }
}
