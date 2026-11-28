use crate::standards::v1_7::subsets::base::io::text_string::{decode_text_string, encode_text_string};
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfCMap, PdfFont, PdfFontKind, PdfFontProgram, PdfToUnicode, PdfToUnicodeMapping};
use crate::standards::v1_7::subsets::base::io::foreign_artifacts::PdfArtifactResourcePort;
#[allow(unused_imports)]
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfBaseEncoding, PdfSimpleEncoding};
#[allow(unused_imports)]
use std::collections::{BTreeMap, HashMap};
#[allow(unused_imports)]
use std::sync::OnceLock;
#[allow(unused_imports)]
use crate::standards::v1_7::subsets::base::io::error::{PResult, PdfEngineError};
use crate::standards::v1_7::subsets::base::modules::fonts::*;
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfCidFont, PdfCidWidthRun, PdfEncodingDifference, PdfFontDescriptor};

#[test]
fn glyph_list_covers_names_programmatic_forms_and_ligatures() {
    assert_eq!(glyph_name_to_unicode("A").as_deref(), Some("A"));
    assert_eq!(glyph_name_to_unicode("germandbls").as_deref(), Some("ß"));
    assert_eq!(glyph_name_to_unicode("uni00E9").as_deref(), Some("é"));
    assert_eq!(glyph_name_to_unicode("u1F600").as_deref(), Some("😀"));
    assert_eq!(glyph_name_to_unicode("f_i").as_deref(), Some("fi"));
    assert_eq!(glyph_name_to_unicode("a.sc").as_deref(), Some("a"));
    assert_eq!(glyph_name_to_unicode("g123"), None);
    assert_eq!(unicode_to_glyph_name('é'), "eacute");
    assert_eq!(unicode_to_glyph_name('A'), "A");
    assert_eq!(unicode_to_glyph_name('\u{2022}'), "bullet");
}

#[test]
fn text_strings_round_trip_pdfdoc_and_utf16() {
    for text in ["Hello", "Straße – „quoted“", "日本語 😀"] {
        assert_eq!(decode_text_string(&encode_text_string(text)), text);
    }
    assert_eq!(encode_text_string("plain"), b"plain");
    assert_eq!(encode_text_string("é").len(), 1);
    assert_eq!(encode_text_string("日")[..2], [0xFE, 0xFF]);
}

#[test]
fn standard_fonts_have_afm_widths_and_aliases_fold() {
    let helvetica = standard_font("Helvetica").unwrap();
    assert_eq!(helvetica.width("A"), Some(667.0));
    assert_eq!(helvetica.width("space"), Some(278.0));
    assert_eq!(standard_font_name("ABCDEF+Arial-BoldMT"), Some("Helvetica-Bold"));
    assert_eq!(standard_font_name("TimesNewRomanPS-BoldItalicMT"), Some("Times-BoldItalic"));
    assert_eq!(standard_font_name("CourierNew"), Some("Courier"));
    assert_eq!(standard_font_name("Wingdings"), None);
    assert_eq!(standard_font("Courier").unwrap().width("W"), Some(600.0));
    assert!(standard_font("Symbol").unwrap().builtin_encoding.iter().any(|(code, name)| *code == 97 && *name == "alpha"));
}

#[test]
fn the_win_ansi_table_shows_every_latin_1_symbol_by_its_own_byte() {
    let font = PdfFont::standard("F1", "Helvetica");
    let codec = FontCodec::new(&font, &crate::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources::default()).unwrap();
    for code in (0xA1u8..=0xFF).filter(|code| *code != 0xAD) {
        let text = char::from(code).to_string();
        assert_eq!(codec.encode(&text), Some(vec![code]), "{text:?} is the byte {code:#x}");
    }
    assert_eq!(codec.encode("20.16 m²"), Some(b"20.16 m\xB2".to_vec()));
}

#[test]
fn simple_font_codec_encodes_and_decodes_with_widths() {
    let font = PdfFont::standard("F1", "Helvetica");
    let codec = FontCodec::new(&font,&crate::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources::default()).unwrap();
    assert!(!codec.is_composite());
    let bytes = codec.encode("Aé").unwrap();
    assert_eq!(bytes, vec![0x41, 0xE9]);
    let glyphs = codec.decode(&bytes);
    assert_eq!(glyphs[0].text.as_deref(), Some("A"));
    assert_eq!(glyphs[0].width, 667.0);
    assert_eq!(glyphs[1].text.as_deref(), Some("é"));
    assert_eq!(codec.decode_text(&bytes).as_deref(), Some("Aé"));
    assert_eq!(codec.text_width("AA"), Some(1334.0));
    assert_eq!(codec.encode("日"), None);
}

#[test]
fn differences_override_the_base_encoding() {
    let mut font = PdfFont::standard("F1", "Helvetica");
    if let PdfFontKind::Type1 { encoding, .. } = &mut font.kind {
        encoding.differences.push(PdfEncodingDifference { code: 0x41, glyph: "bullet".into() });
    }
    let codec = FontCodec::new(&font,&crate::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources::default()).unwrap();
    assert_eq!(codec.decode_text(&[0x41]).as_deref(), Some("•"));
    assert_eq!(codec.encode("•"), Some(vec![0x41]));
}

#[test]
fn composite_font_codec_maps_through_to_unicode_and_cid_widths() {
    let font = PdfFont {
        id: "F0".into(),
        kind: PdfFontKind::Type0 { base_font: "Sans".into(), cmap: PdfCMap::identity_h(), descendant: PdfCidFont { true_type: true, base_font: "Sans".into(), system_info: Default::default(), descriptor: PdfFontDescriptor { font_name: "Sans".into(), ..Default::default() }, default_width: 500.0, widths: vec![PdfCidWidthRun { start_cid: 36, widths: vec![700.0, 710.0] }], default_vertical: None, vertical_metrics: Vec::new(), cid_to_gid: None, program: None, extra: Vec::new() } },
        to_unicode: Some(PdfToUnicode { byte_width: 2, mappings: vec![PdfToUnicodeMapping::Range { low: 36, high: 37, text: "A".into() }] }),
        extra: Vec::new(),
    };
    let codec = FontCodec::new(&font,&crate::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources::default()).unwrap();
    assert!(codec.is_composite());
    assert_eq!(codec.encode("AB"), Some(vec![0, 36, 0, 37]));
    let glyphs = codec.decode(&[0, 36, 0, 37, 0, 99]);
    assert_eq!(glyphs.iter().map(|g| g.width).collect::<Vec<_>>(), vec![700.0, 710.0, 500.0]);
    assert_eq!(glyphs[1].text.as_deref(), Some("B"));
    assert_eq!(glyphs[2].text, None);
    assert_eq!(glyphs[0].glyph_id, Some(36));
}

#[test]
fn composite_font_without_to_unicode_encodes_through_the_embedded_cmap() {
    let program = truetype::synthesize_truetype(1000, &[('A' as u32, 600, vec![vec![(0, 0), (0, 700), (500, 700)]]), ('B' as u32, 650, Vec::new())]);
    let ttf = TrueTypeFont::parse(&program).unwrap();
    use crate::standards::v1_7::subsets::base::io::foreign_artifacts::{NativePdfArtifactResources,PdfArtifactResourcePort};
    let mut resources=NativePdfArtifactResources::default();let reference=resources.admit("s.stdio.font.truetype",crate::standards::v1_7::subsets::base::schema::snapshot::PdfObject::Stream {dict:Vec::new(),data:crate::standards::v1_7::subsets::base::schema::snapshot::stream_bytes(&program),filters:Vec::new()}).unwrap();
    let font = PdfFont {
        id: "F0".into(),
        kind: PdfFontKind::Type0 { base_font: "Synth".into(), cmap: PdfCMap::identity_h(), descendant: PdfCidFont { true_type: true, base_font: "Synth".into(), system_info: Default::default(), descriptor: PdfFontDescriptor { font_name: "Synth".into(), ..Default::default() }, default_width: 1000.0, widths: vec![PdfCidWidthRun { start_cid: 1, widths: vec![600.0, 650.0] }], default_vertical: None, vertical_metrics: Vec::new(), cid_to_gid: None, program: Some(PdfFontProgram::TrueType { reference:reference.clone() }), extra: Vec::new() } },
        to_unicode: None,
        extra: Vec::new(),
    };
    let codec = FontCodec::new(&font,&resources).unwrap();
    assert_eq!(codec.encode("BA"), Some(vec![0, ttf.glyph_for_char('B').unwrap() as u8, 0, 1]));
    assert_eq!(codec.decode_text(&[0, 1]).as_deref(), Some("A"));
    assert_eq!(codec.text_width("AB"), Some(1250.0));
}

#[test]
fn type1_cleartext_encoding_is_read() {
    let program = b"%!PS-AdobeFont-1.0\n/Encoding 256 array\n0 1 255 {1 index exch /.notdef put} for\ndup 65 /alpha put\ndup 66 /beta put\nreadonly def\ncurrentdict end\ncurrentfile eexec\n\x00\x01";
    let encoding = type1_builtin_encoding(program).unwrap();
    assert_eq!(encoding, vec![(65, "alpha".to_string()), (66, "beta".to_string())]);
}

#[test]
fn four_byte_embedded_encoding_and_lazy_unicode_ranges_preserve_supplementary_text(){let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🗺️cmap/🧪️fixtures/🔣️unicode.json")).unwrap();let cmap=cmap::parse_cmap(fixture["encoding"].as_str().unwrap().as_bytes(),"LayoutUTF32");let unicode=cmap::parse_to_unicode(fixture["toUnicode"].as_str().unwrap().as_bytes());assert_eq!(unicode.mappings.len(),fixture["expected"]["rangeStorage"].as_u64().unwrap()as usize);let font=PdfFont{id:"F0".into(),kind:PdfFontKind::Type0{base_font:"Layout semantic text".into(),cmap:PdfCMap::Embedded{cmap},descendant:PdfCidFont{true_type:true,base_font:"Sans".into(),system_info:Default::default(),descriptor:Default::default(),default_width:500.0,widths:Vec::new(),default_vertical:None,vertical_metrics:Vec::new(),cid_to_gid:None,program:None,extra:Vec::new()}},to_unicode:Some(unicode),extra:Vec::new()};let codec=FontCodec::new(&font,&crate::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources::default()).unwrap();let codes=fixture["codes"].as_array().unwrap().iter().map(|code|code.as_u64().unwrap()as u32).collect::<Vec<_>>();let bytes=codes.iter().flat_map(|code|code.to_be_bytes()).collect::<Vec<_>>();assert_eq!(codec.decode_text(&bytes).as_deref(),fixture["text"].as_str());assert!(codec.decode(&bytes).iter().all(|glyph|glyph.code_width==4));assert_eq!(codec.encode(fixture["text"].as_str().unwrap()),Some(bytes));let case=&fixture["mixed"];let mut font=font.clone();if let PdfFontKind::Type0{cmap,..}=&mut font.kind{*cmap=PdfCMap::Embedded{cmap:cmap::parse_cmap(case["encoding"].as_str().unwrap().as_bytes(),"Mixed")};}font.to_unicode=Some(cmap::parse_to_unicode(case["toUnicode"].as_str().unwrap().as_bytes()));let codec=FontCodec::new(&font,&crate::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources::default()).unwrap();let bytes=case["bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as u8).collect::<Vec<_>>();assert_eq!(codec.decode_text(&bytes).as_deref(),case["text"].as_str());assert_eq!(codec.decode(&bytes).iter().map(|glyph|glyph.code_width).collect::<Vec<_>>(),vec![1,2,3,4]);assert_eq!(codec.encode(case["text"].as_str().unwrap()),Some(bytes));}


#[test]
fn equal_numeric_codes_keep_their_physical_widths() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🗺️cmap/🧪️fixtures/🔣️unicode.json")).unwrap();
    let case = &fixture["sameNumericCode"];
    let encoding = cmap::parse_cmap(case["encoding"].as_str().unwrap().as_bytes(), "RepeatedCode");
    let font = PdfFont {
        id: "F0".into(),
        kind: PdfFontKind::Type0 {
            base_font: "Sans".into(),
            cmap: PdfCMap::Embedded { cmap: encoding },
            descendant: PdfCidFont {
                true_type: true, base_font: "Sans".into(), system_info: Default::default(),
                descriptor: Default::default(), default_width: 500.0, widths: Vec::new(),
                default_vertical: None, vertical_metrics: Vec::new(), cid_to_gid: None,
                program: None, extra: Vec::new(),
            },
        },
        to_unicode: Some(cmap::parse_to_unicode(case["toUnicode"].as_str().unwrap().as_bytes())),
        extra: Vec::new(),
    };
    let resources = crate::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources::default();
    let codec = FontCodec::new(&font, &resources).unwrap();
    let bytes: Vec<u8> = serde_json::from_value(case["bytes"].clone()).unwrap();
    let codes: Vec<u32> = serde_json::from_value(case["codes"].clone()).unwrap();
    let widths: Vec<u32> = serde_json::from_value(case["widths"].clone()).unwrap();
    let spaces: Vec<bool> = serde_json::from_value(case["spaces"].clone()).unwrap();

    assert_eq!(codec.character_codes(&bytes).collect::<Vec<_>>(), codes);
    let glyphs = codec.decode(&bytes);
    assert_eq!(glyphs.iter().map(|glyph| glyph.code).collect::<Vec<_>>(), codes);
    assert_eq!(glyphs.iter().map(|glyph| glyph.code_width).collect::<Vec<_>>(), widths);
    assert_eq!(glyphs.iter().map(|glyph| glyph.is_space_char).collect::<Vec<_>>(), spaces);
    assert!(glyphs.iter().all(|glyph| glyph.cid == 1));
    assert_eq!(codec.decode_text(&bytes).as_deref(), case["text"].as_str());
    assert!(codec.decode_codes(&codes).iter().all(|glyph| glyph.code_width == 1 && glyph.is_space_char));
    assert_eq!(codec.decode_text(&[]).as_deref(), Some(""));
    assert_eq!(codec.decode_text(&[0xFF]), None);
}

#[test]
fn borrowed_simple_opentype_uses_the_original_program_and_codes() {
    verify_embedded_font(include_str!("📐️simple-opentype.txt"), false);
}

#[test]
fn borrowed_identity_cid_truetype_uses_the_original_program_and_codes() {
    verify_embedded_font(include_str!("📐️cid-truetype.txt"), true);
}

fn verify_embedded_font(fixture: &str, composite: bool) {
    use crate::standards::v1_7::subsets::base::io::foreign_artifacts::{NativePdfArtifactResources, PdfArtifactResourcePort};
    use crate::standards::v1_7::subsets::base::modules::lexer::{CosGrant, CosStatus, Lexer};
    use crate::standards::v1_7::subsets::base::schema::snapshot::{ObjRef, PdfDictEntry, PdfObject, PdfStreamFilter};
    use crate::standards::v1_7::subsets::base::schema::stream_roles::PdfStreamRoleValue;

    let mut fixture = fixture.lines();
    let (title, kind) = if composite {
        ("pdf-cid-truetype-v1", "s.stdio.font.truetype")
    } else {
        ("pdf-simple-opentype-v1", "s.stdio.font.opentype")
    };
    assert_eq!(fixture.next(), Some(title));
    let parse = |body: &str| Lexer::new(body.as_bytes()).parse_object().unwrap();
    let font = parse(fixture.next().unwrap());
    let descendant = composite.then(|| parse(fixture.next().unwrap()));
    let descriptor = parse(fixture.next().unwrap());
    let decode = |line: &str| {
        (0..line.len()).step_by(2).map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap()).collect::<Vec<_>>()
    };
    let program = decode(fixture.next().unwrap());
    let cmap = decode(fixture.next().unwrap());
    let codes = decode(fixture.next().unwrap());
    let expected = fixture.next().unwrap();
    let program_sha256 = [fixture.next().unwrap(), fixture.next().unwrap()];
    assert!(fixture.next().is_none());

    let id = |num| ObjRef { num, gen: 0 };
    let stream = |dict, data: Vec<u8>, filters| PdfObject::Stream { dict, data: crate::standards::v1_7::subsets::base::schema::snapshot::stream_bytes(&data), filters };
    let descriptor_id = 6 + u32::from(composite);
    let program_id = descriptor_id + 1;
    let cmap_id = descriptor_id + 2;
    let program_key = if composite {
        PdfDictEntry::new("Length1", PdfObject::Int(program.len() as i64))
    } else {
        PdfDictEntry::new("Subtype", PdfObject::name("OpenType"))
    };
    let mut dependencies = vec![id(descriptor_id), id(cmap_id), id(program_id)];
    if composite { dependencies.push(id(6)); }

    for (index, filters) in [vec![], vec![PdfStreamFilter::Flate { predictor: None }]].into_iter().enumerate() {
        let native_program = stream(vec![program_key.clone()], program.clone(), filters);
        let native_cmap = stream(vec![], cmap.clone(), vec![]);
        let mut inspect = |owner: ObjRef, read: &mut dyn FnMut(Option<&PdfObject>)| {
            let object = match owner.num {
                5 => Some(&font),
                number if number == descriptor_id => Some(&descriptor),
                number if number == program_id => Some(&native_program),
                number if number == cmap_id => Some(&native_cmap),
                6 => descendant.as_ref(),
                _ => None,
            };
            read(object);
        };
        let mut cursor = PdfEmbeddedFontCursor::new(id(5), &font).unwrap();
        let grant = CosGrant { work: 1, allocation_bytes: 32_640, release_bytes: 32_768 };
        let mut complete = false;
        for _ in 0..32_768 {
            let turn = cursor.advance(&mut inspect, grant);
            assert!(turn.work <= 1 && turn.allocated_bytes <= grant.allocation_bytes && turn.released_bytes <= grant.release_bytes);
            match turn.status.unwrap() {
                CosStatus::Complete { .. } => { complete = true; break; }
                CosStatus::More => {}
                status => panic!("unexpected font cursor status {status:?}"),
            }
        }
        assert!(complete && cursor.publication_bytes("F1") <= grant.allocation_bytes);
        let admitted = cursor.take("F1").unwrap();
        assert_eq!(admitted.dependencies(), dependencies);
        assert!(matches!(&admitted.roles[0].value, PdfStreamRoleValue::UnicodeMap { mapping }
            if Some(mapping) == admitted.font.to_unicode.as_ref()));
        let PdfStreamRoleValue::FontProgram { program } = &admitted.roles[1].value else { unreachable!() };
        assert_eq!(matches!(program, PdfFontProgram::TrueType { .. }), composite);
        let reference = program.reference();
        assert_eq!(reference.artifact_id, format!("pdf:{kind}:sha256:{}", program_sha256[index]));
        let mut resources = NativePdfArtifactResources::default();
        assert_eq!(resources.admit(kind, native_program).unwrap(), *reference);
        let codec = FontCodec::new(&admitted.font, &resources).unwrap();
        assert_eq!(codec.decode_text(&codes).as_deref(), Some(expected));
        assert_eq!(codec.encode(expected).as_deref(), Some(codes.as_slice()));
        for glyph in codec.decode(&codes) {
            assert!(codec.glyph_outline(glyph.glyph_id.unwrap()).is_some_and(|segments| !segments.is_empty()));
        }
    }
}

#[test]
fn every_base14_program_exists_matches_its_provenance_and_is_selected() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🖼️base14");
    let provenance = std::fs::read_to_string(format!("{directory}/PROVENANCE.tsv")).expect("recorded provenance");
    let rows: Vec<Vec<&str>> = provenance.lines().map(|line| line.split('\t').collect()).collect();
    assert_eq!(rows.len(), 14);
    for row in rows {
        let bytes = std::fs::read(format!("{directory}/{}", row[1])).unwrap_or_else(|_| panic!("missing font asset {}", row[1]));
        assert_eq!(bytes.len(), row[2].parse::<usize>().unwrap(), "{}", row[1]);
        assert_eq!(&bytes[..2], &[1, 0], "CFF header of {}", row[1]);
        assert!(row[4].contains("commit") && row[5].contains("AGPL"), "provenance of {}", row[1]);
        let program = super::standard_outline_program(row[0]).unwrap_or_else(|| panic!("{} has no outline program", row[0]));
        assert_eq!(program, &bytes[..], "{}", row[0]);
    }
}
