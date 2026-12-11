//! 🧾️ Canonical binary input for a registered original-query job. Actor authority travels in the Source lease.

const MAGIC: [u8; 4] = *b"SQO1";
const FIELDS: usize = 4;
pub const HEADER_BYTES: usize = MAGIC.len() + FIELDS * 4;
const MAXIMUM_ID_BYTES: usize = 256;

/// 📜️ Borrows the exact query request and verified pair bytes from one immutable input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OriginalQueryWire<'a> {
    pub document: &'a str,
    pub link: &'a str,
    pub pack: &'a [u8],
    pub spr: &'a [u8],
}

impl<'a> OriginalQueryWire<'a> {
    /// 🔎️ Borrows the four ordered fields after checking their lengths and exact end of input.
    pub fn parse(wire: &'a [u8]) -> Option<Self> {
        let (header, mut bytes) = wire.split_at_checked(HEADER_BYTES)?;
        if header[..MAGIC.len()] != MAGIC { return None; }
        let mut fields = [&[][..]; FIELDS];
        for (index, word) in header[MAGIC.len()..].chunks_exact(4).enumerate() {
            let length = usize::try_from(u32::from_be_bytes(word.try_into().ok()?)).ok()?;
            (fields[index], bytes) = bytes.split_at_checked(length)?;
        }
        let [document, link, pack, spr] = fields;
        if !bytes.is_empty() || !valid_lengths(fields.map(<[u8]>::len)) { return None; }
        Some(Self { document: std::str::from_utf8(document).ok()?, link: std::str::from_utf8(link).ok()?, pack, spr })
    }

    /// 📏️ Encodes the fixed header so the caller can fund and stream the four existing slices.
    pub fn header(self) -> Option<[u8; HEADER_BYTES]> {
        let fields = self.fields();
        let lengths = fields.map(<[u8]>::len);
        if !valid_lengths(lengths) { return None; }
        let mut header = [0; HEADER_BYTES];
        header[..MAGIC.len()].copy_from_slice(&MAGIC);
        for (target, length) in header[MAGIC.len()..].chunks_exact_mut(4).zip(lengths) {
            target.copy_from_slice(&u32::try_from(length).ok()?.to_be_bytes());
        }
        Some(header)
    }

    /// 📦️ Returns the four canonical source slices in their wire order.
    pub fn fields(self) -> [&'a [u8]; FIELDS] {
        [self.document.as_bytes(), self.link.as_bytes(), self.pack, self.spr]
    }
}

fn valid_lengths([document, link, pack, spr]: [usize; FIELDS]) -> bool {
    (1..=MAXIMUM_ID_BYTES).contains(&document)
        && (1..=MAXIMUM_ID_BYTES).contains(&link)
        && pack != 0 && spr != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Fixture {
        document: String,
        link: String,
        pack: Vec<u8>,
        spr: Vec<u8>,
        negative: Vec<String>,
    }

    #[test]
    fn original_query_binary_wire_matches_its_portable_fixture() {
        let fixture: Fixture = serde_json::from_str(include_str!("original-query-wire.json")).unwrap();
        let request = OriginalQueryWire { document: &fixture.document, link: &fixture.link, pack: &fixture.pack, spr: &fixture.spr };
        let mut wire = request.header().unwrap().to_vec();
        for field in request.fields() { wire.extend_from_slice(field); }
        assert_eq!(OriginalQueryWire::parse(&wire), Some(request));
        for failure in fixture.negative {
            let mut corrupted = wire.clone();
            match failure.as_str() {
                "magic" => corrupted[0] = 0,
                "more" => corrupted.push(0),
                "less" => { corrupted.pop(); },
                "empty-link" => corrupted[8..12].fill(0),
                "bad-utf8" => corrupted[HEADER_BYTES] = 255,
                "overflow" => corrupted[12..16].fill(255),
                _ => panic!("unknown fixture case"),
            }
            assert!(OriginalQueryWire::parse(&corrupted).is_none(), "{failure}");
        }
    }
}
