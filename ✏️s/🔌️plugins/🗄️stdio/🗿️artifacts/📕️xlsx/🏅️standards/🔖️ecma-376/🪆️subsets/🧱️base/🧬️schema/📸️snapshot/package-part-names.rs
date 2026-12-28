//! 📦 Original worksheet package name inventory.

use super::XlsxSnapshot;

/// 📦 Borrows the package names that can occupy a worksheet part location.
#[derive(Clone, Copy)]
pub struct PackagePartNames<'a> {
    snapshot: &'a XlsxSnapshot,
}

impl<'a> PackagePartNames<'a> {
    pub fn new(snapshot: &'a XlsxSnapshot) -> Self { Self { snapshot } }

    /// 📏 Reports the number of XML, opaque and content-type names in package order.
    pub fn count(self) -> usize {
        self.snapshot.xml_parts.len()
            .saturating_add(self.snapshot.opc.parts.len())
            .saturating_add(self.snapshot.opc.content_types.overrides.len())
    }

    /// 📍 Borrows one package name without traversing any prior names.
    pub fn get(self, index: usize) -> Option<&'a str> {
        let xml = &self.snapshot.xml_parts;
        let opaque = &self.snapshot.opc.parts;
        let Some(index) = index.checked_sub(xml.len()) else { return xml.get(index).map(|part| part.path.as_str()); };
        let Some(index) = index.checked_sub(opaque.len()) else { return opaque.get(index).map(|part| part.path.as_str()); };
        self.snapshot.opc.content_types.overrides.get(index).map(|(name, _)| name.as_str())
    }
}
