//! 💾️ Binary representation of `stdio.dwg` (snapshot): the pack codec and the DWG wire vocabulary (sentinels,
//! CRC, header decrypt, bit reader, version stamp) that the byte reader (`io::import`) and writer (`io::export`) share.

pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::standards::v_ac1024::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_constraints::DwgConstraintNode;
use semio_s_artifact_stdio_dwg_snapshot_objects_associativity::DwgEvaluationGraph;
use crate::standards::v_ac1024::subsets::any::schema::snapshot::STDIO_DWG_DOCUMENT_SCHEMA;
use framework_schema::ArtifactSchema;
use std::fmt;
use semio_framework_value::{ValueError, ValueRefusalKind};

impl pack::snapshot::ArtifactPack for DwgSnapshot {
    /// 🪶️ Publishes this owner's complete authored relational snapshot capability.
    

    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for DwgSnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {
        Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())
    }
}
}

//#region 🧶️Wire
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn dwg_version_sentinel(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() < 6 {
        return Err("DWG too short for AC10xx header".into());
    }
    let head = &bytes[0..6];
    if head[0] != b'A' || head[1] != b'C' || !head[2].is_ascii_digit() || !head[3].is_ascii_digit() {
        return Err("missing AC10xx DWG version sentinel".into());
    }
    if !head[4].is_ascii_digit() || !head[5].is_ascii_digit() {
        return Err("invalid AC10xx version digits".into());
    }
    Ok(String::from_utf8_lossy(head).into_owned())
}
/// 🗓️🌐 Reads `maint_version` (offset 0x12) and `codepage` (offset 0x13-0x14 LE) from the plain
/// file-header preamble shared by every AC1015+ DWG file, per LibreDWG's own
/// `header.spec` field order (`zero_one_or_three@0x0B`, `thumbnail_address@0x0D`,
/// `dwg_version@0x11`, `maint_version@0x12`, `codepage@0x13`). Truncated headers are rejected.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_version_header_fields(bytes: &[u8]) -> Result<(u8, u16), String> {
    let maintenance_version = *bytes.get(0x12).ok_or("DWG header is too short for maintenance version")?;
    let codepage = bytes.get(0x13..0x15).ok_or("DWG header is too short for codepage")?;
    Ok((maintenance_version, u16::from_le_bytes([codepage[0], codepage[1]])))
}
/// 🕸️ Evaluation graph nodes, edges, and adjacency indexes.
pub type DwgEvaluationGraphIndexes = (Vec<[i32; 4]>, Vec<[i32; 5]>, Vec<(usize, usize)>);
//#region 🔖️R2004FileHeaderDecrypt
/// 🔓 R2004+ file header "decryption" -- not real security, a fixed LCG-generated one-time pad
/// (the classic Borland/MSVC `rand()` constants: `seed = seed*0x343fd + 0x269ec3`, upper 16 bits
/// of the running seed XORed per byte). Symmetric -- the same function both encrypts and decrypts.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decrypt_r2004_header(src: &[u8]) -> Vec<u8> {
    let mut rseed: u32 = 1;
    src.iter()
        .map(|&b| {
            rseed = rseed.wrapping_mul(0x343fd).wrapping_add(0x269ec3);
            b ^ ((rseed >> 0x10) & 0xFF) as u8
        })
        .collect()
}
pub const R2004_HEADER_LEN: usize = 0x6c;
//#endregion 🔖️R2004FileHeaderDecrypt
//#region 🔖️CodePages
/// 🔤️ The upper halves (bytes `0x80..=0xFF`) of the single-byte Windows code pages, by their DWG code-page
/// index; undefined bytes are U+FFFD.
const DWG_CODE_PAGES: [(u16, &str); 10] = [
    (28, "\u{20ac}\u{fffd}\u{201a}\u{fffd}\u{201e}\u{2026}\u{2020}\u{2021}\u{fffd}\u{2030}\u{160}\u{2039}\u{15a}\u{164}\u{17d}\u{179}\u{fffd}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{fffd}\u{2122}\u{161}\u{203a}\u{15b}\u{165}\u{17e}\u{17a}\u{a0}\u{2c7}\u{2d8}\u{141}\u{a4}\u{104}\u{a6}\u{a7}\u{a8}\u{a9}\u{15e}\u{ab}\u{ac}\u{ad}\u{ae}\u{17b}\u{b0}\u{b1}\u{2db}\u{142}\u{b4}\u{b5}\u{b6}\u{b7}\u{b8}\u{105}\u{15f}\u{bb}\u{13d}\u{2dd}\u{13e}\u{17c}\u{154}\u{c1}\u{c2}\u{102}\u{c4}\u{139}\u{106}\u{c7}\u{10c}\u{c9}\u{118}\u{cb}\u{11a}\u{cd}\u{ce}\u{10e}\u{110}\u{143}\u{147}\u{d3}\u{d4}\u{150}\u{d6}\u{d7}\u{158}\u{16e}\u{da}\u{170}\u{dc}\u{dd}\u{162}\u{df}\u{155}\u{e1}\u{e2}\u{103}\u{e4}\u{13a}\u{107}\u{e7}\u{10d}\u{e9}\u{119}\u{eb}\u{11b}\u{ed}\u{ee}\u{10f}\u{111}\u{144}\u{148}\u{f3}\u{f4}\u{151}\u{f6}\u{f7}\u{159}\u{16f}\u{fa}\u{171}\u{fc}\u{fd}\u{163}\u{2d9}"),
    (29, "\u{402}\u{403}\u{201a}\u{453}\u{201e}\u{2026}\u{2020}\u{2021}\u{20ac}\u{2030}\u{409}\u{2039}\u{40a}\u{40c}\u{40b}\u{40f}\u{452}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{fffd}\u{2122}\u{459}\u{203a}\u{45a}\u{45c}\u{45b}\u{45f}\u{a0}\u{40e}\u{45e}\u{408}\u{a4}\u{490}\u{a6}\u{a7}\u{401}\u{a9}\u{404}\u{ab}\u{ac}\u{ad}\u{ae}\u{407}\u{b0}\u{b1}\u{406}\u{456}\u{491}\u{b5}\u{b6}\u{b7}\u{451}\u{2116}\u{454}\u{bb}\u{458}\u{405}\u{455}\u{457}\u{410}\u{411}\u{412}\u{413}\u{414}\u{415}\u{416}\u{417}\u{418}\u{419}\u{41a}\u{41b}\u{41c}\u{41d}\u{41e}\u{41f}\u{420}\u{421}\u{422}\u{423}\u{424}\u{425}\u{426}\u{427}\u{428}\u{429}\u{42a}\u{42b}\u{42c}\u{42d}\u{42e}\u{42f}\u{430}\u{431}\u{432}\u{433}\u{434}\u{435}\u{436}\u{437}\u{438}\u{439}\u{43a}\u{43b}\u{43c}\u{43d}\u{43e}\u{43f}\u{440}\u{441}\u{442}\u{443}\u{444}\u{445}\u{446}\u{447}\u{448}\u{449}\u{44a}\u{44b}\u{44c}\u{44d}\u{44e}\u{44f}"),
    (30, "\u{20ac}\u{fffd}\u{201a}\u{192}\u{201e}\u{2026}\u{2020}\u{2021}\u{2c6}\u{2030}\u{160}\u{2039}\u{152}\u{fffd}\u{17d}\u{fffd}\u{fffd}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{2dc}\u{2122}\u{161}\u{203a}\u{153}\u{fffd}\u{17e}\u{178}\u{a0}\u{a1}\u{a2}\u{a3}\u{a4}\u{a5}\u{a6}\u{a7}\u{a8}\u{a9}\u{aa}\u{ab}\u{ac}\u{ad}\u{ae}\u{af}\u{b0}\u{b1}\u{b2}\u{b3}\u{b4}\u{b5}\u{b6}\u{b7}\u{b8}\u{b9}\u{ba}\u{bb}\u{bc}\u{bd}\u{be}\u{bf}\u{c0}\u{c1}\u{c2}\u{c3}\u{c4}\u{c5}\u{c6}\u{c7}\u{c8}\u{c9}\u{ca}\u{cb}\u{cc}\u{cd}\u{ce}\u{cf}\u{d0}\u{d1}\u{d2}\u{d3}\u{d4}\u{d5}\u{d6}\u{d7}\u{d8}\u{d9}\u{da}\u{db}\u{dc}\u{dd}\u{de}\u{df}\u{e0}\u{e1}\u{e2}\u{e3}\u{e4}\u{e5}\u{e6}\u{e7}\u{e8}\u{e9}\u{ea}\u{eb}\u{ec}\u{ed}\u{ee}\u{ef}\u{f0}\u{f1}\u{f2}\u{f3}\u{f4}\u{f5}\u{f6}\u{f7}\u{f8}\u{f9}\u{fa}\u{fb}\u{fc}\u{fd}\u{fe}\u{ff}"),
    (32, "\u{20ac}\u{fffd}\u{201a}\u{192}\u{201e}\u{2026}\u{2020}\u{2021}\u{fffd}\u{2030}\u{fffd}\u{2039}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{fffd}\u{2122}\u{fffd}\u{203a}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{a0}\u{385}\u{386}\u{a3}\u{a4}\u{a5}\u{a6}\u{a7}\u{a8}\u{a9}\u{fffd}\u{ab}\u{ac}\u{ad}\u{ae}\u{2015}\u{b0}\u{b1}\u{b2}\u{b3}\u{384}\u{b5}\u{b6}\u{b7}\u{388}\u{389}\u{38a}\u{bb}\u{38c}\u{bd}\u{38e}\u{38f}\u{390}\u{391}\u{392}\u{393}\u{394}\u{395}\u{396}\u{397}\u{398}\u{399}\u{39a}\u{39b}\u{39c}\u{39d}\u{39e}\u{39f}\u{3a0}\u{3a1}\u{fffd}\u{3a3}\u{3a4}\u{3a5}\u{3a6}\u{3a7}\u{3a8}\u{3a9}\u{3aa}\u{3ab}\u{3ac}\u{3ad}\u{3ae}\u{3af}\u{3b0}\u{3b1}\u{3b2}\u{3b3}\u{3b4}\u{3b5}\u{3b6}\u{3b7}\u{3b8}\u{3b9}\u{3ba}\u{3bb}\u{3bc}\u{3bd}\u{3be}\u{3bf}\u{3c0}\u{3c1}\u{3c2}\u{3c3}\u{3c4}\u{3c5}\u{3c6}\u{3c7}\u{3c8}\u{3c9}\u{3ca}\u{3cb}\u{3cc}\u{3cd}\u{3ce}\u{fffd}"),
    (33, "\u{20ac}\u{fffd}\u{201a}\u{192}\u{201e}\u{2026}\u{2020}\u{2021}\u{2c6}\u{2030}\u{160}\u{2039}\u{152}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{2dc}\u{2122}\u{161}\u{203a}\u{153}\u{fffd}\u{fffd}\u{178}\u{a0}\u{a1}\u{a2}\u{a3}\u{a4}\u{a5}\u{a6}\u{a7}\u{a8}\u{a9}\u{aa}\u{ab}\u{ac}\u{ad}\u{ae}\u{af}\u{b0}\u{b1}\u{b2}\u{b3}\u{b4}\u{b5}\u{b6}\u{b7}\u{b8}\u{b9}\u{ba}\u{bb}\u{bc}\u{bd}\u{be}\u{bf}\u{c0}\u{c1}\u{c2}\u{c3}\u{c4}\u{c5}\u{c6}\u{c7}\u{c8}\u{c9}\u{ca}\u{cb}\u{cc}\u{cd}\u{ce}\u{cf}\u{11e}\u{d1}\u{d2}\u{d3}\u{d4}\u{d5}\u{d6}\u{d7}\u{d8}\u{d9}\u{da}\u{db}\u{dc}\u{130}\u{15e}\u{df}\u{e0}\u{e1}\u{e2}\u{e3}\u{e4}\u{e5}\u{e6}\u{e7}\u{e8}\u{e9}\u{ea}\u{eb}\u{ec}\u{ed}\u{ee}\u{ef}\u{11f}\u{f1}\u{f2}\u{f3}\u{f4}\u{f5}\u{f6}\u{f7}\u{f8}\u{f9}\u{fa}\u{fb}\u{fc}\u{131}\u{15f}\u{ff}"),
    (34, "\u{20ac}\u{fffd}\u{201a}\u{192}\u{201e}\u{2026}\u{2020}\u{2021}\u{2c6}\u{2030}\u{fffd}\u{2039}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{2dc}\u{2122}\u{fffd}\u{203a}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{a0}\u{a1}\u{a2}\u{a3}\u{20aa}\u{a5}\u{a6}\u{a7}\u{a8}\u{a9}\u{d7}\u{ab}\u{ac}\u{ad}\u{ae}\u{af}\u{b0}\u{b1}\u{b2}\u{b3}\u{b4}\u{b5}\u{b6}\u{b7}\u{b8}\u{b9}\u{f7}\u{bb}\u{bc}\u{bd}\u{be}\u{bf}\u{5b0}\u{5b1}\u{5b2}\u{5b3}\u{5b4}\u{5b5}\u{5b6}\u{5b7}\u{5b8}\u{5b9}\u{fffd}\u{5bb}\u{5bc}\u{5bd}\u{5be}\u{5bf}\u{5c0}\u{5c1}\u{5c2}\u{5c3}\u{5f0}\u{5f1}\u{5f2}\u{5f3}\u{5f4}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{5d0}\u{5d1}\u{5d2}\u{5d3}\u{5d4}\u{5d5}\u{5d6}\u{5d7}\u{5d8}\u{5d9}\u{5da}\u{5db}\u{5dc}\u{5dd}\u{5de}\u{5df}\u{5e0}\u{5e1}\u{5e2}\u{5e3}\u{5e4}\u{5e5}\u{5e6}\u{5e7}\u{5e8}\u{5e9}\u{5ea}\u{fffd}\u{fffd}\u{200e}\u{200f}\u{fffd}"),
    (35, "\u{20ac}\u{67e}\u{201a}\u{192}\u{201e}\u{2026}\u{2020}\u{2021}\u{2c6}\u{2030}\u{679}\u{2039}\u{152}\u{686}\u{698}\u{688}\u{6af}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{6a9}\u{2122}\u{691}\u{203a}\u{153}\u{200c}\u{200d}\u{6ba}\u{a0}\u{60c}\u{a2}\u{a3}\u{a4}\u{a5}\u{a6}\u{a7}\u{a8}\u{a9}\u{6be}\u{ab}\u{ac}\u{ad}\u{ae}\u{af}\u{b0}\u{b1}\u{b2}\u{b3}\u{b4}\u{b5}\u{b6}\u{b7}\u{b8}\u{b9}\u{61b}\u{bb}\u{bc}\u{bd}\u{be}\u{61f}\u{6c1}\u{621}\u{622}\u{623}\u{624}\u{625}\u{626}\u{627}\u{628}\u{629}\u{62a}\u{62b}\u{62c}\u{62d}\u{62e}\u{62f}\u{630}\u{631}\u{632}\u{633}\u{634}\u{635}\u{636}\u{d7}\u{637}\u{638}\u{639}\u{63a}\u{640}\u{641}\u{642}\u{643}\u{e0}\u{644}\u{e2}\u{645}\u{646}\u{647}\u{648}\u{e7}\u{e8}\u{e9}\u{ea}\u{eb}\u{649}\u{64a}\u{ee}\u{ef}\u{64b}\u{64c}\u{64d}\u{64e}\u{f4}\u{64f}\u{650}\u{f7}\u{651}\u{f9}\u{652}\u{fb}\u{fc}\u{200e}\u{200f}\u{6d2}"),
    (36, "\u{20ac}\u{fffd}\u{201a}\u{fffd}\u{201e}\u{2026}\u{2020}\u{2021}\u{fffd}\u{2030}\u{fffd}\u{2039}\u{fffd}\u{a8}\u{2c7}\u{b8}\u{fffd}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{fffd}\u{2122}\u{fffd}\u{203a}\u{fffd}\u{af}\u{2db}\u{fffd}\u{a0}\u{fffd}\u{a2}\u{a3}\u{a4}\u{fffd}\u{a6}\u{a7}\u{d8}\u{a9}\u{156}\u{ab}\u{ac}\u{ad}\u{ae}\u{c6}\u{b0}\u{b1}\u{b2}\u{b3}\u{b4}\u{b5}\u{b6}\u{b7}\u{f8}\u{b9}\u{157}\u{bb}\u{bc}\u{bd}\u{be}\u{e6}\u{104}\u{12e}\u{100}\u{106}\u{c4}\u{c5}\u{118}\u{112}\u{10c}\u{c9}\u{179}\u{116}\u{122}\u{136}\u{12a}\u{13b}\u{160}\u{143}\u{145}\u{d3}\u{14c}\u{d5}\u{d6}\u{d7}\u{172}\u{141}\u{15a}\u{16a}\u{dc}\u{17b}\u{17d}\u{df}\u{105}\u{12f}\u{101}\u{107}\u{e4}\u{e5}\u{119}\u{113}\u{10d}\u{e9}\u{17a}\u{117}\u{123}\u{137}\u{12b}\u{13c}\u{161}\u{144}\u{146}\u{f3}\u{14d}\u{f5}\u{f6}\u{f7}\u{173}\u{142}\u{15b}\u{16b}\u{fc}\u{17c}\u{17e}\u{2d9}"),
    (37, "\u{20ac}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{2026}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{a0}\u{e01}\u{e02}\u{e03}\u{e04}\u{e05}\u{e06}\u{e07}\u{e08}\u{e09}\u{e0a}\u{e0b}\u{e0c}\u{e0d}\u{e0e}\u{e0f}\u{e10}\u{e11}\u{e12}\u{e13}\u{e14}\u{e15}\u{e16}\u{e17}\u{e18}\u{e19}\u{e1a}\u{e1b}\u{e1c}\u{e1d}\u{e1e}\u{e1f}\u{e20}\u{e21}\u{e22}\u{e23}\u{e24}\u{e25}\u{e26}\u{e27}\u{e28}\u{e29}\u{e2a}\u{e2b}\u{e2c}\u{e2d}\u{e2e}\u{e2f}\u{e30}\u{e31}\u{e32}\u{e33}\u{e34}\u{e35}\u{e36}\u{e37}\u{e38}\u{e39}\u{e3a}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{e3f}\u{e40}\u{e41}\u{e42}\u{e43}\u{e44}\u{e45}\u{e46}\u{e47}\u{e48}\u{e49}\u{e4a}\u{e4b}\u{e4c}\u{e4d}\u{e4e}\u{e4f}\u{e50}\u{e51}\u{e52}\u{e53}\u{e54}\u{e55}\u{e56}\u{e57}\u{e58}\u{e59}\u{e5a}\u{e5b}\u{fffd}\u{fffd}\u{fffd}\u{fffd}"),
    (44, "\u{20ac}\u{fffd}\u{201a}\u{192}\u{201e}\u{2026}\u{2020}\u{2021}\u{2c6}\u{2030}\u{fffd}\u{2039}\u{152}\u{fffd}\u{fffd}\u{fffd}\u{fffd}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2013}\u{2014}\u{2dc}\u{2122}\u{fffd}\u{203a}\u{153}\u{fffd}\u{fffd}\u{178}\u{a0}\u{a1}\u{a2}\u{a3}\u{a4}\u{a5}\u{a6}\u{a7}\u{a8}\u{a9}\u{aa}\u{ab}\u{ac}\u{ad}\u{ae}\u{af}\u{b0}\u{b1}\u{b2}\u{b3}\u{b4}\u{b5}\u{b6}\u{b7}\u{b8}\u{b9}\u{ba}\u{bb}\u{bc}\u{bd}\u{be}\u{bf}\u{c0}\u{c1}\u{c2}\u{102}\u{c4}\u{c5}\u{c6}\u{c7}\u{c8}\u{c9}\u{ca}\u{cb}\u{300}\u{cd}\u{ce}\u{cf}\u{110}\u{d1}\u{309}\u{d3}\u{d4}\u{1a0}\u{d6}\u{d7}\u{d8}\u{d9}\u{da}\u{db}\u{dc}\u{1af}\u{303}\u{df}\u{e0}\u{e1}\u{e2}\u{103}\u{e4}\u{e5}\u{e6}\u{e7}\u{e8}\u{e9}\u{ea}\u{eb}\u{301}\u{ed}\u{ee}\u{ef}\u{111}\u{f1}\u{323}\u{f3}\u{f4}\u{1a1}\u{f6}\u{f7}\u{f8}\u{f9}\u{fa}\u{fb}\u{fc}\u{1b0}\u{20ab}\u{ff}"),
];
/// 🔎️ Whether [`dwg_code_page_text`] decodes `code_page` without loss: UTF-8, ASCII, Latin-1 and the
/// single-byte Windows pages. The double-byte East Asian pages are not.
pub fn dwg_code_page_is_supported(code_page: u16) -> bool {
    code_page <= 2 || DWG_CODE_PAGES.iter().any(|(index, _)| *index == code_page)
}
/// 🔤️ The text of the code-page `bytes` of a pre-2007 string, up to its terminating NUL.
pub fn dwg_code_page_text(code_page: u16, bytes: &[u8]) -> String {
    let bytes = bytes.split(|byte| *byte == 0).next().unwrap_or_default();
    if code_page == 0 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let upper = DWG_CODE_PAGES.iter().find(|(index, _)| *index == code_page).map(|(_, upper)| *upper);
    bytes
        .iter()
        .map(|byte| match (upper, byte.checked_sub(0x80)) {
            (Some(upper), Some(offset)) => upper.chars().nth(usize::from(offset)).unwrap_or(char::REPLACEMENT_CHARACTER),
            _ => char::from(*byte),
        })
        .collect()
}
//#endregion 🔖️CodePages
//#region 🔖️TextSource
/// 📝️ Where the text fields of one record live: in the trailing UTF-16 string stream (AC1021 and
/// later) or inline between the other fields as code-page strings (before AC1021). Decoders call
/// [`DwgText::read`] in the field order of the specification, which serves both.
pub enum DwgText<'a> {
    Stream(DwgBitReader<'a>),
    Inline(u16),
}
impl DwgText<'_> {
    pub fn read(&mut self, data: &mut DwgBitReader<'_>) -> Result<String, String> {
        match self {
            Self::Stream(strings) => strings.read_tu(),
            Self::Inline(code_page) => data.read_text(*code_page),
        }
    }
    pub fn is_inline(&self) -> bool {
        matches!(self, Self::Inline(_))
    }
}
//#endregion 🔖️TextSource
//#region 🔖️DwgStructuralCodec
//#region DwgBits
#[derive(Clone)]
pub struct DwgBitReader<'a> {
    pub bytes: &'a [u8],
    pub byte_pos: usize,
    bit: u8,
}
impl<'a> DwgBitReader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, byte_pos: 0, bit: 0 }
    }

    pub fn at_bit(bytes: &'a [u8], bit_pos: usize) -> Result<Self, String> {
        if bit_pos > bytes.len().saturating_mul(8) {
            return Err("dwg bitstream position exceeds payload".to_string());
        }
        Ok(Self { bytes, byte_pos: bit_pos / 8, bit: (bit_pos % 8) as u8 })
    }

    pub fn read_bit(&mut self) -> Result<bool, String> {
        if self.byte_pos >= self.bytes.len() {
            return Err("dwg bitstream underflow".to_string());
        }
        let value = (self.bytes[self.byte_pos] >> (7 - self.bit)) & 1 != 0;
        self.bit += 1;
        if self.bit == 8 {
            self.bit = 0;
            self.byte_pos += 1;
        }
        Ok(value)
    }

    pub fn read_bits(&mut self, count: u8) -> Result<u64, String> {
        let mut value = 0u64;
        for _ in 0..count {
            value = (value << 1) | self.read_bit()? as u64;
        }
        Ok(value)
    }

    pub fn skip_bits(&mut self, count: usize) -> Result<(), String> {
        let position = self.bit_position();
        let remaining = self.bytes.len().saturating_mul(8).saturating_sub(position);
        let advanced = count.min(remaining);
        if advanced != 0 {
            let end = position + advanced;
            self.byte_pos = end / 8;
            self.bit = (end % 8) as u8;
        }
        if advanced == count { Ok(()) } else { Err("dwg bitstream underflow".into()) }
    }

    pub fn bit_position(&self) -> usize {
        self.byte_pos.saturating_mul(8).saturating_add(self.bit as usize)
    }

    pub fn read_b(&mut self) -> Result<bool, String> {
        self.read_bit()
    }

    pub fn read_bb(&mut self) -> Result<u8, String> {
        Ok(self.read_bits(2)? as u8)
    }

    pub fn read_3b(&mut self) -> Result<u8, String> {
        let mut value = 0u8;
        for _ in 0..3 {
            let bit = self.read_b()?;
            value = (value << 1) | u8::from(bit);
            if !bit {
                break;
            }
        }
        Ok(value)
    }

    pub fn read_rc(&mut self) -> Result<u8, String> {
        Ok(self.read_bits(8)? as u8)
    }

    pub fn read_rs(&mut self) -> Result<u16, String> {
        let lo = self.read_rc()? as u16;
        let hi = self.read_rc()? as u16;
        Ok(lo | (hi << 8))
    }

    pub fn read_rl(&mut self) -> Result<u32, String> {
        let lo = self.read_rs()? as u32;
        let hi = self.read_rs()? as u32;
        Ok(lo | (hi << 16))
    }

    pub fn read_rll(&mut self) -> Result<u64, String> {
        let lo = self.read_rl()? as u64;
        let hi = self.read_rl()? as u64;
        Ok(lo | (hi << 32))
    }

    pub fn read_rd(&mut self) -> Result<f64, String> {
        let lo = self.read_rl()? as u64;
        let hi = self.read_rl()? as u64;
        Ok(f64::from_bits(lo | (hi << 32)))
    }

    pub fn read_bs(&mut self) -> Result<u16, String> {
        match self.read_bb()? {
            0 => self.read_rs(),
            1 => Ok(self.read_rc()? as u16),
            2 => Ok(0),
            _ => Ok(256),
        }
    }

    pub fn read_bl(&mut self) -> Result<u32, String> {
        match self.read_bb()? {
            0 => self.read_rl(),
            1 => Ok(self.read_rc()? as u32),
            2 => Ok(0),
            _ => Err("invalid BL flag".to_string()),
        }
    }

    pub fn read_bll(&mut self) -> Result<u64, String> {
        let byte_count = usize::from(self.read_3b()?);
        let mut value = 0u64;
        for shift in 0..byte_count {
            value |= u64::from(self.read_rc()?) << (shift * 8);
        }
        Ok(value)
    }

    pub fn read_bd(&mut self) -> Result<f64, String> {
        let position = self.bit_position();
        match self.read_bb()? {
            0 => self.read_rd(),
            1 => Ok(1.0),
            2 => Ok(0.0),
            _ => {
                let mut probe = self.clone();
                let next = probe.read_bits(16).unwrap_or(0);
                Err(format!("invalid BD flag at bit {position}, next={next:016b}"))
            }
        }
    }

    pub fn read_dd(&mut self, default: f64) -> Result<f64, String> {
        let mut bytes = default.to_le_bytes();
        match self.read_bb()? {
            0 => Ok(default),
            1 => {
                for byte in bytes.iter_mut().take(4) {
                    *byte = self.read_rc()?;
                }
                Ok(f64::from_le_bytes(bytes))
            }
            2 => {
                bytes[4] = self.read_rc()?;
                bytes[5] = self.read_rc()?;
                for byte in bytes.iter_mut().take(4) {
                    *byte = self.read_rc()?;
                }
                Ok(f64::from_le_bytes(bytes))
            }
            _ => self.read_rd(),
        }
    }

    pub fn read_bt(&mut self) -> Result<f64, String> {
        if self.read_b()? {
            Ok(0.0)
        } else {
            self.read_bd()
        }
    }

    pub fn read_2rd(&mut self) -> Result<[f64; 2], String> {
        Ok([self.read_rd()?, self.read_rd()?])
    }

    pub fn read_3bd(&mut self) -> Result<[f64; 3], String> {
        Ok([self.read_bd()?, self.read_bd()?, self.read_bd()?])
    }

    pub fn read_be(&mut self) -> Result<[f64; 3], String> {
        if self.read_b()? {
            Ok([0.0, 0.0, 1.0])
        } else {
            self.read_3bd()
        }
    }

    pub fn read_tv(&mut self) -> Result<String, String> {
        let length = self.read_bs()? as usize;
        let bytes = (0..length).map(|_| self.read_rc()).collect::<Result<Vec<_>, _>>()?;
        Ok(bytes.iter().take_while(|byte| **byte != 0).map(|byte| char::from(*byte)).collect())
    }

    /// 📝️ A TV string decoded with the drawing's code page.
    pub fn read_text(&mut self, code_page: u16) -> Result<String, String> {
        let length = self.read_bs()? as usize;
        let bytes = (0..length).map(|_| self.read_rc()).collect::<Result<Vec<_>, _>>()?;
        Ok(dwg_code_page_text(code_page, &bytes))
    }

    pub fn read_tu(&mut self) -> Result<String, String> {
        let position = self.bit_position();
        let length = self.read_bs()? as usize;
        let mut units = Vec::with_capacity(length);
        for _ in 0..length {
            units.push(self.read_rs().map_err(|error| format!("{error} in TU at bit {position}, length {length}"))?);
        }
        String::from_utf16(&units).map_err(|error| format!("invalid DWG UTF-16 string: {error}"))
    }

    pub fn read_ms(&mut self) -> Result<u32, String> {
        let mut value = 0u64;
        for shift in [0, 15, 30] {
            let chunk = self.read_rs()?;
            value |= u64::from(chunk & 0x7FFF) << shift;
            if chunk & 0x8000 == 0 {
                return u32::try_from(value).map_err(|_| "dwg modular-short overflow".into());
            }
        }
        Err("dwg modular-short overflow".into())
    }

    pub fn read_umc(&mut self) -> Result<u64, String> {
        let mut value = 0u64;
        for shift in (0..56).step_by(7) {
            let byte = self.read_rc()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err("dwg unsigned modular-char overflow".into())
    }

    pub fn read_bot(&mut self) -> Result<u16, String> {
        match self.read_bb()? {
            0 => Ok(self.read_rc()?.into()),
            1 => Ok(u16::from(self.read_rc()?) + 0x1f0),
            _ => self.read_rs(),
        }
    }

    pub fn read_handle(&mut self) -> Result<(u8, u64), String> {
        let head = self.read_rc()?;
        let code = head >> 4;
        let len = head & 0x0F;
        if len > 8 {
            return Err(format!("dwg handle of {len} bytes exceeds 64 bits"));
        }
        let mut value = 0u64;
        for _ in 0..len {
            value = (value << 8) | self.read_rc()? as u64;
        }
        Ok((code, value))
    }

    pub fn pad_to_byte(&mut self) {
        if self.bit != 0 {
            self.bit = 0;
            self.byte_pos += 1;
        }
    }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn dwg_crc16(seed: u16, data: &[u8]) -> u16 {
    let mut crc = seed;
    for &byte in data {
        crc ^= byte as u16;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xA001;
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}
//#endregion DwgBits
//#region DwgWrite
pub const DWG_SENTINEL_CLASSES_BEGIN: [u8; 16] = [0x8D, 0xA1, 0xC4, 0xB8, 0xC4, 0xA9, 0xF8, 0xC5, 0xC0, 0xDC, 0xF4, 0x5F, 0xE7, 0xCF, 0xB6, 0x8A];
//#endregion DwgWrite
//#region DwgRead
pub const DWG_PREVIEW_BEGIN: [u8; 16] = [0x1f, 0x25, 0x6d, 0x07, 0xd4, 0x36, 0x28, 0x28, 0x9d, 0x57, 0xca, 0x3f, 0x9d, 0x44, 0x10, 0x2b];
pub const DWG_PREVIEW_END: [u8; 16] = [0xe0, 0xda, 0x92, 0xf8, 0x2b, 0xc9, 0xd7, 0xd7, 0x62, 0xa8, 0x35, 0xc0, 0x62, 0xbb, 0xef, 0xd4];
pub const DWG_HEADER_BEGIN: [u8; 16] = [0xcf, 0x7b, 0x1f, 0x23, 0xfd, 0xde, 0x38, 0xa9, 0x5f, 0x7c, 0x68, 0xb8, 0x4e, 0x6d, 0x33, 0x5f];
pub const DWG_HEADER_END: [u8; 16] = [0x30, 0x84, 0xe0, 0xdc, 0x02, 0x21, 0xc7, 0x56, 0xa0, 0x83, 0x97, 0x47, 0xb1, 0x92, 0xcc, 0xa0];
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn evaluation_graph_indexes(graph: &semio_s_artifact_stdio_dwg_snapshot_objects_associativity::DwgEvaluationGraph) -> Result<DwgEvaluationGraphIndexes, String> {
    let mut node_indexes = std::collections::BTreeMap::new();
    for (index, node) in graph.nodes.iter().enumerate() {
        if node.id == 0 || node.expression_handle == 0 || node_indexes.insert(node.id, index).is_some() {
            return Err("evaluation graph contains an invalid or duplicate node".into());
        }
    }
    let mut endpoints = Vec::with_capacity(graph.edges.len());
    let mut incoming = vec![Vec::<usize>::new(); graph.nodes.len()];
    let mut outgoing = vec![Vec::<usize>::new(); graph.nodes.len()];
    for (index, edge) in graph.edges.iter().enumerate() {
        if edge.reference_count == 0 || edge.invertible || edge.suppressed {
            return Err("evaluation graph edge state is unsupported".into());
        }
        let from = *node_indexes.get(&edge.from_node_id).ok_or("evaluation graph edge source is missing")?;
        let to = *node_indexes.get(&edge.to_node_id).ok_or("evaluation graph edge target is missing")?;
        outgoing[from].push(index);
        incoming[to].push(index);
        endpoints.push((from, to));
    }
    let mut degree = incoming.iter().map(Vec::len).collect::<Vec<_>>();
    let mut queue = std::collections::VecDeque::from_iter(degree.iter().enumerate().filter_map(|(index, degree)| (*degree == 0).then_some(index)));
    let mut visited = 0usize;
    while let Some(node) = queue.pop_front() {
        visited += 1;
        for &edge in &outgoing[node] {
            let target = endpoints[edge].1;
            degree[target] -= 1;
            if degree[target] == 0 {
                queue.push_back(target);
            }
        }
    }
    if visited != graph.nodes.len() {
        return Err("evaluation graph must be acyclic".into());
    }
    let node_relations = (0..graph.nodes.len())
        .map(|index| {
            [incoming[index].first().map_or(-1, |value| *value as i32), incoming[index].last().map_or(-1, |value| *value as i32), outgoing[index].first().map_or(-1, |value| *value as i32), outgoing[index].last().map_or(-1, |value| *value as i32)]
        })
        .collect();
    let mut edge_relations = vec![[-1i32; 5]; graph.edges.len()];
    for list in incoming.iter().chain(outgoing.iter()) {
        for (position, edge) in list.iter().copied().enumerate() {
            let pair = if position == 0 { -1 } else { list[position - 1] as i32 };
            let next = list.get(position + 1).map_or(-1, |value| *value as i32);
            if incoming.iter().any(|candidate| std::ptr::eq(candidate, list)) {
                edge_relations[edge][0] = pair;
                edge_relations[edge][1] = next;
            } else {
                edge_relations[edge][2] = pair;
                edge_relations[edge][3] = next;
            }
        }
    }
    Ok((node_relations, edge_relations, endpoints))
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn constraint_node_id(node: &semio_s_artifact_stdio_dwg_snapshot_objects_constraints::DwgConstraintNode) -> i32 {
    use semio_s_artifact_stdio_dwg_snapshot_objects_constraints::DwgConstraintNode;
    match node {
        DwgConstraintNode::ConstrainedImplicitPoint(value) => value.geometry.node.id,
        DwgConstraintNode::PointCurveConstraint(value)
        | DwgConstraintNode::PointCoincidenceConstraint(value)
        | DwgConstraintNode::PerpendicularConstraint(value)
        | DwgConstraintNode::ParallelConstraint(value)
        | DwgConstraintNode::MidPointConstraint(value)
        | DwgConstraintNode::EqualLengthConstraint(value)
        | DwgConstraintNode::ColinearConstraint(value)
        | DwgConstraintNode::FixedConstraint(value) => value.node.id,
        DwgConstraintNode::ConstrainedBoundedLine(value) => value.geometry.node.id,
        DwgConstraintNode::DistanceConstraint(value) => value.explicit.geometric.node.id,
        DwgConstraintNode::HorizontalConstraint(value) | DwgConstraintNode::VerticalConstraint(value) => value.geometric.node.id,
        DwgConstraintNode::ConstrainedDatumLine(value) => value.geometry.node.id,
    }
}
//#endregion DwgRead
//#endregion 🔖️DwgStructuralCodec
//#endregion 🧶️Wire
