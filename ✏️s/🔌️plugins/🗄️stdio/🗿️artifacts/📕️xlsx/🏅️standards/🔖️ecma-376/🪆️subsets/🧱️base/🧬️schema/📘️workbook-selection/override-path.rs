//! 📍 Bounded exact selection of a package content-type override.

use semio_s_artifact_stdio_zip_opc::opc::OpcPackage;

/// 🔎️ Finds the first physical override named exactly `/` followed by the resolved part bytes.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContentTypeOverrideCursor { next: usize, offset: usize, comparing: bool, selected: Option<usize>, complete: bool }

impl ContentTypeOverrideCursor {
    /// ⏭️ Examines at most `maximum_work` records or path bytes; package and part must remain unchanged between turns.
    pub fn advance(&mut self, package: &OpcPackage, part: &[u8], maximum_work: usize) -> (usize, bool) {
        let mut used = 0;
        while used < maximum_work && !self.complete {
            used += 1;
            let Some((name, _)) = package.content_types.overrides.get(self.next) else { self.complete = true; break };
            if !self.comparing {
                if part.len().checked_add(1) != Some(name.len()) || name.as_bytes().first() != Some(&b'/') { self.next += 1; continue; }
                if part.is_empty() { self.selected = Some(self.next); self.complete = true; break; }
                self.comparing = true;
                continue;
            }
            if name.as_bytes()[self.offset + 1] != part[self.offset] { self.next += 1; self.offset = 0; self.comparing = false; continue; }
            self.offset += 1;
            if self.offset == part.len() { self.selected = Some(self.next); self.complete = true; }
        }
        (used, self.complete)
    }

    /// 📍 Returns the first matching physical index once the scan has completed.
    pub fn index(&self) -> Option<usize> { self.selected }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_first_exact_override_with_bounded_resumable_work() {
        assert!(include_str!("🧪️tests/override-path.json").contains("xl/worksheets/sheet1.xml"));
        let mut package = OpcPackage::default();
        package.content_types.overrides = ["xl/ö.xml", "//xl/ö.xml", "/xl/ö.xml", "/xl/ö.xml", "/other"].into_iter().map(|name| (name.into(), "type".into())).collect();
        let path = "xl/ö.xml".as_bytes();
        let mut cursor = ContentTypeOverrideCursor::default();
        assert_eq!(cursor.advance(&package, path, 0), (0, false));
        for _ in 0..4 { assert!(!cursor.advance(&package, path, 1).1); }
        let checkpoint = cursor;
        while !cursor.advance(&package, path, 1).1 {}
        assert_eq!(cursor.index(), Some(2));
        assert_eq!(cursor.advance(&package, path, 1), (0, true));
        let mut resumed = checkpoint;
        while !resumed.advance(&package, path, 3).1 {}
        assert_eq!(resumed.index(), cursor.index());
        let mut absent = ContentTypeOverrideCursor::default();
        while !absent.advance(&package, "XL/ö.xml".as_bytes(), 1).1 {}
        assert_eq!(absent.index(), None);
    }
}
