//! 🧪️ Compiles the live style owner with a minimal XML and attribute boundary; the full editor test owns real XML integration.

mod cell_address {
    #[derive(Clone, Debug)]
    pub struct Attribute { pub name: String, pub value: String }
    #[derive(Clone, Debug)]
    pub enum XmlNode { Element { attrs: Vec<Attribute>, children: Vec<XmlNode> } }
    pub mod worksheet_cells {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct WorksheetCellPosition { pub path: [usize; 3], pub row: u32, pub col: u32, pub explicit: bool }
    }
    #[derive(Clone, Copy, Debug, Default)]
    pub struct WorksheetAttributeCursor { index: usize, selected: Option<usize>, complete: bool }
    impl WorksheetAttributeCursor {
        fn advance_for(&mut self, nodes: &[&XmlNode], expected: &str, _: &[&str], grant: usize) -> Result<(usize, bool), &'static str> {
            let XmlNode::Element { attrs, .. } = nodes.last().ok_or("missing")?;
            let mut used = 0;
            while used < grant && !self.complete {
                if let Some(attr) = attrs.get(self.index) {
                    used += 1;
                    if attr.name == expected { self.selected = Some(self.index); self.complete = true; } else { self.index += 1; }
                } else { self.complete = true; }
            }
            Ok((used, self.complete))
        }
        fn value<'a>(&self, node: &'a XmlNode) -> Option<&'a str> {
            let XmlNode::Element { attrs, .. } = node;
            Some(&attrs.get(self.selected?)?.value)
        }
    }
    #[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🎨️cell-style/🦀️.rs"]
    pub mod worksheet_cell_style;
}

#[test]
fn real_owner_observes_values_in_small_turns_and_binds_inputs() {
    use cell_address::{Attribute, XmlNode, worksheet_cell_style::{AuthoredCellStyle as A, CellStyleCursor, CellStyleStatus as S}, worksheet_cells::WorksheetCellPosition};
    for (raw, expected) in [(None, A::Absent), (Some("0"), A::Explicit(0)), (Some("+02"), A::Explicit(2)), (Some("3"), A::OutOfRange(3)), (Some(""), A::Malformed), (Some(" 1"), A::Malformed), (Some("-1"), A::Malformed), (Some("4294967296"), A::Malformed)] {
        let cell = XmlNode::Element { attrs: raw.map(|value| vec![Attribute { name:"s".into(), value:value.into() }]).unwrap_or_default(), children:vec![] };
        let root = XmlNode::Element { attrs:vec![], children:vec![XmlNode::Element { attrs:vec![], children:vec![XmlNode::Element { attrs:vec![], children:vec![cell] }] }] };
        let position = Some(WorksheetCellPosition { path:[0,0,0], row:1, col:0, explicit:true });
        for grant in [1,2,7] {
            let mut cursor = CellStyleCursor::default();
            assert_eq!(cursor.advance(&root, position, [3;32], 3, 0), Ok((0,S::Progress)));
            for _ in 0..1000 {
                let (work, status) = cursor.advance(&root, position, [4;32], 3, grant).unwrap();
                assert!(work <= grant);
                if let S::Complete(actual) = status { assert_eq!(actual, expected); break; }
            }
            assert_eq!(cursor.raw_style(&root, position, [4;32], 3).unwrap(), raw);
            assert!(cursor.advance(&root, position, [5;32], 3, grant).is_err());
            assert!(cursor.raw_style(&root, position, [4;32], 4).is_err());
            assert!(cursor.advance(&root.clone(), position, [4;32], 3, grant).is_err());
        }
    }
}
