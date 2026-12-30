//! 🔤 Unicode default full case-fold lookup over the shared neutral case-fold record.

const HEADER: [u8; 8] = [b'S', b'C', b'F', b'1', 16, 0, 0, 0];
const ROW_BYTES: usize = 16;
type Row = [u8; ROW_BYTES];

pub struct CaseFoldTable<'a>(&'a [Row]);

fn point(row: &Row, index: usize) -> u32 {
    u32::from_be_bytes(row.as_chunks::<4>().0[index])
}

#[test]
fn shared_unicode_table_folds_non_ascii_scalars() {
    let bytes = include_bytes!("🗑️generated/case-fold-16.bin");
    let table = CaseFoldTable::from_bytes(bytes).expect("case-fold data");
    for (input, expected) in [("Maße", "masse"), ("İıI", "i̇ıi"), ("Σσς", "σσσ"), ("Ꭰꭰ", "ᎠᎠ"), ("ﬃ", "ffi")] {
        assert_eq!(input.chars().flat_map(|point| table.fold(point)).collect::<String>(), expected);
    }
    assert!(CaseFoldTable::from_bytes(&bytes[..bytes.len() - 1]).is_none());
}

impl<'a> CaseFoldTable<'a> {
    /// 📥 Admits the exact version, extent, ordering and padding of an immutable record.
    pub fn from_bytes(bytes: &'a [u8]) -> Option<Self> {
        let body = bytes.strip_prefix(&HEADER)?;
        let (count, body) = body.split_first_chunk::<4>()?;
        let count = u32::from_be_bytes(*count);
        let (rows, rest) = body.as_chunks::<ROW_BYTES>();
        if count == 0 || count > u32::from(u16::MAX) || count as usize != rows.len() || !rest.is_empty() {
            return None;
        }
        let mut prior = None;
        for row in rows {
            let source = point(row, 0);
            let [first, second, third] = [point(row, 1), point(row, 2), point(row, 3)];
            if prior.is_some_and(|prior| prior >= source)
                || char::from_u32(source).is_none()
                || first == 0
                || [first, second, third].iter().any(|point| char::from_u32(*point).is_none())
                || (second == 0 && third != 0)
            {
                return None;
            }
            prior = Some(source);
        }
        Some(Self(rows))
    }

    /// 🔎 Looks up one original scalar and yields the mapping in authored order.
    pub fn fold(&self, character: char) -> impl Iterator<Item = char> {
        let folded = self.0.binary_search_by_key(&(character as u32), |row| point(row, 0)).ok()
            .map(|index| {
                let row = &self.0[index];
                [1, 2, 3].map(|column| {
                    let encoded = point(row, column);
                    (encoded != 0).then(|| char::from_u32(encoded)).flatten()
                })
            })
            .unwrap_or([Some(character), None, None]);
        folded.into_iter().flatten()
    }
}
