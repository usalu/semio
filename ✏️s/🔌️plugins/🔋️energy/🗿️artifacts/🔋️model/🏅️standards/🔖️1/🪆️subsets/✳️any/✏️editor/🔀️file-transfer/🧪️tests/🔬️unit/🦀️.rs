use super::*;
use crate::editor_commands::{localized, MODEL_EXPORT_FORMATS, RESULT_EXPORT_FORMATS};
use crate::natural_file::decode;
use semio_plugin::kernel::media_export_bytes;

const ADDRESS_MODEL: &str = "600";

fn bestest() -> EnergyModelSnapshot {
    let model: crate::model::Model = semio_framework_pack_json::from_json_str(&semio_s_plugin_energy_engine_bestest::model_json(ADDRESS_MODEL).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    EnergyModelSnapshot::from_model(&model).unwrap()
}

fn download(effects: &[Effect]) -> (String, Vec<u8>) {
    let Some(Effect::DownloadMediaExport { filename, data, encoding, .. }) = effects.first() else { panic!("no download: {effects:?}") };
    (filename.clone(), media_export_bytes(data, encoding.as_deref()).expect("the shell decodes the download"))
}

#[test]
fn every_offered_format_is_a_declared_export_kind_and_every_declared_kind_is_offered() {
    let offered: std::collections::BTreeSet<&str> = MODEL_EXPORT_FORMATS.iter().chain(RESULT_EXPORT_FORMATS).map(|(_, kind, _)| *kind).collect();
    let declared: std::collections::BTreeSet<&str> = crate::snapshot::ENERGY_MODEL_EXPORT_STDIO_KINDS.iter().copied().collect();
    assert_eq!(offered, declared);
}

#[test]
fn every_lossless_format_opens_as_the_same_model() {
    let original = bestest();
    for (format, ..) in MODEL_EXPORT_FORMATS.iter().filter(|(format, ..)| matches!(*format, "json" | "txt" | "zip")) {
        let (_, bytes) = download(&export_model(&original, "case 600", format, Some(Locale::En)).unwrap());
        let (back, notice) = decode(&bytes).unwrap();
        assert!(notice.is_none(), "{format}: {notice:?}");
        assert_eq!(semio_framework_pack_json::to_json_string(&back), semio_framework_pack_json::to_json_string(&original), "{format}");
    }
}

#[test]
fn the_energyplus_formats_open_and_are_readable_by_third_party_readers() {
    let original = bestest();
    let zones = serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&original)).unwrap()["model"]["zones"].as_array().unwrap().len();
    let (_, bytes) = download(&export_model(&original, "case 600", "epjson", None).unwrap());
    let tree: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(tree["Zone"].as_object().unwrap().len(), zones);
    assert!(decode(&bytes).is_ok());
    let (_, bytes) = download(&export_model(&original, "case 600", "idf", None).unwrap());
    assert!(String::from_utf8(bytes.clone()).unwrap().contains("Version,"));
    assert!(decode(&bytes).is_ok());
}

#[test]
fn natural_idf_import_retains_the_exact_reason_without_publishing_a_model() {
    use crate::natural_file::{fault_notices, stream};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("idf-admission.json")).unwrap();
    let bytes = |key: &str| serde_json::from_value::<Vec<u8>>(fixture[key].clone()).unwrap();
    let (_, idf) = download(&export_model(&bestest(), "case 600", "idf", None).unwrap());
    let trailing = fixture["trailingObject"].as_str().unwrap().as_bytes();
    for (body, code) in [([idf.clone(), trailing.to_vec()].concat(), "malformedCode"), ([bytes("invalidUtf8"), idf.clone()].concat(), "encodingCode")] {
        let mut decoder = stream();
        for chunk in body.chunks(127) { decoder.push(chunk).unwrap(); }
        assert!(decoder.finish().is_err());
        let notice = decoder.take_notice().unwrap();
        assert!(notice.is_refusal());
        assert_eq!(notice.code, fixture[code].as_str().unwrap());
        assert!(fault_notices().iter().any(|(code, _)| *code == notice.code.as_str()));
        if code == "malformedCode" {
            assert!(notice.params.iter().any(|(name, value)| name == "en" && value.contains("terminating semicolon")));
            assert!(notice.params.iter().any(|(name, value)| name == "de" && value.contains("ungültige Eingabe")));
        }
    }
    let (signed, _) = decode(&[bytes("utf8Signature"), idf.clone()].concat()).unwrap();
    let (plain, _) = decode(&idf).unwrap();
    assert_eq!(semio_framework_pack_json::to_json_string(&signed), semio_framework_pack_json::to_json_string(&plain));
}

#[test]
fn rejected_gbxml_reports_the_localized_refusal_at_the_stream_boundary() {
    use crate::natural_file::{fault_notices, stream};
    use semio_ui_locale::Terminology;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("gbxml-refusal.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let xml = row["xml"].as_str().unwrap();
        let body = match row["encoding"].as_str().unwrap() {
            "utf8" => xml.as_bytes().to_vec(),
            "utf16le-tail" => [0xfeff].into_iter().chain(xml.encode_utf16()).flat_map(u16::to_le_bytes).chain([0]).collect(),
            encoding => panic!("unknown test encoding {encoding}"),
        };
        let mut decoder = stream();
        for chunk in body.chunks(7) { decoder.push(chunk).unwrap(); }
        assert!(decoder.finish().is_err(), "{}", row["label"]);
        let notice = decoder.take_notice().unwrap();
        assert!(notice.is_refusal());
        assert_eq!(notice.code, row["code"].as_str().unwrap());
        assert!(decoder.take_notice().is_none());
        let (_, label) = fault_notices().iter().find(|(code, _)| *code == notice.code.as_str()).unwrap();
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_eq!(label.resolve(Terminology::ALL[0], locale), fixture["labels"][notice.code.as_str()][key].as_str().unwrap());
        }
    }
}

#[test]
fn a_zip_export_is_a_zip_archive_to_a_third_party_reader() {
    let (name, bytes) = download(&export_model(&bestest(), "case 600", "zip", None).unwrap());
    assert!(name.ends_with(".zip"));
    assert!(::zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap().len() > 0);
}

#[test]
fn a_refusal_is_told_in_one_language_and_has_a_declared_notice() {
    let fault = export_results::<semio_framework_tool_run::payload_stream::ToolRunPayloadView<'static>>(None, &|_| String::new(), "m", "csv", None).unwrap_err();
    assert_eq!(fault.message, "energy.export.no-run");
    assert_eq!(localized(fault.clone(), Some(Locale::De)).message, "Es gibt noch keine Simulationsergebnisse. Zuerst die Simulation ausführen.");
    assert_eq!(localized(fault.clone(), Some(Locale::En)).message, "There are no simulation results yet. Run the simulation first.");
    let unknown = export_model(&bestest(), "m", "pdf", Some(Locale::En)).unwrap_err();
    for code in [fault.code.0.as_str(), unknown.code.0.as_str(), "energy.export.not-utf8", "energy.export.model", "energy.export.refused"] {
        assert!(crate::natural_file::fault_notices().iter().any(|(declared, _)| *declared == code), "{code}");
    }
}

#[test]
fn central_air_export_keeps_format_specific_guidance_and_native_json() {
    let bytes = include_bytes!("../../../../🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json");
    let (snapshot, _) = decode(bytes).unwrap();
    for format in ["idf", "epjson"] {
        let fault = export_model(&snapshot, "central air", format, None).unwrap_err();
        assert_eq!(fault.code.0, "energy.export.central-air");
        assert_eq!(fault.param("format"), Some(format));
        let en = localized(fault.clone(), Some(Locale::En)).message;
        let de = localized(fault, Some(Locale::De)).message;
        assert!(en.contains(&format!("EnergyPlus {format}")) && en.contains("choose JSON"));
        assert!(de.contains(&format!("EnergyPlus {format}")) && de.contains("JSON auswählen"));
    }
    let (name, written) = download(&export_model(&snapshot, "central air", "json", None).unwrap());
    assert!(name.ends_with(".json"));
    let (reopened, _) = decode(&written).unwrap();
    assert_eq!(semio_framework_pack_json::to_json_string(&snapshot), semio_framework_pack_json::to_json_string(&reopened));
}

#[test]
fn energyplus_export_returns_the_same_file_with_bilingual_notices() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("energyplus-notices.json")).unwrap();
    let weather = crate::session::EnergyWeatherSource::HeatingDesignDay.link();
    let mut document: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&bestest())).unwrap();
    document["weatherLink"] = serde_json::from_str(&semio_framework_pack_json::to_json_string(&weather)).unwrap();
    let snapshot: EnergyModelSnapshot = semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in fixture["formats"].as_array().unwrap() {
        let format = row["id"].as_str().unwrap();
        let baseline = export_model(&snapshot, "model", format, None).unwrap();
        let (name, bytes) = download(&baseline);
        assert!(name.ends_with(row["extension"].as_str().unwrap()));
        assert!(!bytes.is_empty());
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let effects = export_model(&snapshot, "model", format, Some(locale)).unwrap();
            assert_eq!(download(&effects), (name.clone(), bytes.clone()));
            let notice = fixture["notices"][key].as_str().unwrap();
            assert!(effects.iter().any(|effect| matches!(effect, Effect::Notify { message } if message.contains(notice))));
        }
    }
}

#[test]
fn external_weather_export_discloses_the_missing_bytes_without_changing_the_download() {
    use crate::session::EnergyWeatherSource;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("weather-export.json")).unwrap();
    for source in fixture["sources"].as_array().unwrap() {
        let selected = match source["id"].as_str().unwrap() {
            "none" => None,
            "denver" => EnergyWeatherSource::DenverTmy3.link(),
            "synthetic" => EnergyWeatherSource::SyntheticTestClimate.link(),
            "heating" => EnergyWeatherSource::HeatingDesignDay.link(),
            "cooling" => EnergyWeatherSource::CoolingDesignDay.link(),
            "linked" => {
                let mut link = EnergyWeatherSource::DenverTmy3.link().unwrap();
                link.target.artifact_id = "personal-weather".into();
                Some(link)
            }
            other => panic!("unknown source: {other}"),
        };
        let mut document: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&bestest())).unwrap();
        document["weatherLink"] = serde_json::from_str(&semio_framework_pack_json::to_json_string(&selected)).unwrap();
        let snapshot: EnergyModelSnapshot = semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for format in fixture["formats"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()) {
            let baseline = download(&export_model(&snapshot, "model", format, None).unwrap());
            for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
                let effects = export_model(&snapshot, "model", format, Some(locale)).unwrap();
                assert_eq!(download(&effects), baseline);
                let notices: Vec<&str> = effects.iter().filter_map(|effect| match effect { Effect::Notify { message } => Some(message.as_str()), _ => None }).collect();
                if source["warn"].as_bool().unwrap() {
                    assert_eq!(notices, vec![fixture["messages"][key].as_str().unwrap()]);
                } else {
                    assert!(notices.is_empty(), "{format}: {source}");
                }
            }
        }
    }
}

#[test]
fn svg_preview_exports_the_fixture_geometry_and_rejects_excess_work() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("energy-preview.json")).unwrap();
    let io = crate::media_export::io();
    let port = io.ports.iter().find(|port| port.id == "image:out").unwrap();
    assert_eq!(port.direction, semio_plugin::MediaPortDirection::Out);
    assert_eq!(port.media_type, semio_framework::MediaType { class: semio_framework::MediaClass::TwoD, form: semio_framework::MediaForm::Vector });
    assert_eq!(port.kind_id.as_deref(), Some("2d.image"));
    assert_eq!(MODEL_EXPORT_FORMATS[0].0, fixture["defaultExport"].as_str().unwrap());
    let mut model: crate::model::Model = semio_framework_pack_json::from_json_str(&semio_s_plugin_energy_engine_bestest::model_json(ADDRESS_MODEL).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let surface = model.surfaces[0].clone();
    model.surfaces.clear();
    model.fenestrations.clear();
    model.shading_surfaces.clear();
    for (index, item) in fixture["states"][1]["surfaces"].as_array().unwrap().iter().enumerate() {
        let mut row = surface.clone();
        row.id = crate::model::EntityId(index as u32 + 1);
        row.vertices_m = serde_json::from_value(item["vertices"].clone()).unwrap();
        model.surfaces.push(row);
    }
    let door: serde_json::Value = serde_json::from_str(include_str!("preview-doors.json")).unwrap();
    let host = &model.surfaces[0];
    model.doors = vec![crate::model::Door { id: crate::model::EntityId(950_003), name: "Entry".into(), surface_id: host.id, construction_id: host.construction_id, area_m2: 1.75, height_m: 1.75, sill_height_m: 0.0, vertices_m: serde_json::from_value(door["doorVerticesMeters"].clone()).unwrap() }];
    let snapshot = EnergyModelSnapshot::from_model(&model).unwrap();
    let effects = export_model(&snapshot, "model", "svg", None).unwrap();
    assert!(matches!(&effects[0], Effect::DownloadMediaExport { mime_type, encoding: None, .. } if mime_type == "image/svg+xml"));
    let (name, bytes) = download(&effects);
    assert_eq!(name, "model.svg");
    let svg = String::from_utf8(bytes).unwrap();
    let mut preview = ModelPreview::default();
    assert!(!preview.advance(&snapshot, 0).unwrap());
    let mut turns = 0;
    while !preview.advance(&snapshot, 1).unwrap() {
        turns += 1;
        assert!(turns < 1000);
    }
    assert!(turns > 1);
    assert_eq!(preview.finish().unwrap(), svg.as_bytes());
    let mut paid = ModelPreview::default();
    let mut sequence = 0;
    let mut receipt = Default::default();
    let denied = semio_framework_value::RetainedCloneGrant::default();
    let mut cx = semio_plugin::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, denied), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut receipt);
    assert!(!paid.advance_paid(&snapshot, &mut cx).unwrap());
    assert_eq!(cx.retained_progress(), Default::default());
    drop(cx);
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: PREVIEW_STEP_BYTES, maximum_capacity_bytes: PREVIEW_PAGE_BYTES, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut receipt = Default::default();
    let mut cx = semio_plugin::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, grant), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut receipt);
    assert!(!paid.advance_paid(&snapshot, &mut cx).unwrap());
    assert_eq!(cx.retained_progress().retained_capacity_bytes, PREVIEW_PAGE_BYTES);
    drop(cx);
    let mut receipt = Default::default();
    let mut cx = semio_plugin::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, semio_framework_value::RetainedCloneGrant::one_payload_turn(PREVIEW_STEP_BYTES - 1, 1)), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut receipt);
    assert!(!paid.advance_paid(&snapshot, &mut cx).unwrap());
    assert_eq!(cx.retained_progress(), Default::default());
    drop(cx);
    let mut paged = Vec::new();
    let mut complete = false;
    for _ in 0..1000 {
        let mut receipt = Default::default();
        let mut cx = semio_plugin::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, grant), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut receipt);
        if paid.page_ready() {
            paged.extend(paid.take_paid_page(&mut cx).unwrap().unwrap());
        } else if complete {
            break;
        } else {
            complete = paid.advance_paid(&snapshot, &mut cx).unwrap();
        }
    }
    assert!(complete);
    assert_eq!(paged, svg.as_bytes());
    let mut large = model.clone();
    for index in 0..100 {
        let mut row = surface.clone();
        row.id = crate::model::EntityId(index + 3);
        large.surfaces.push(row);
    }
    let large = EnergyModelSnapshot::from_model(&large).unwrap();
    let expected = model_preview(&large).unwrap();
    let mut paid = ModelPreview::default();
    let mut output = Vec::new();
    let mut pages = 0;
    let mut complete = false;
    for _ in 0..10000 {
        let mut receipt = Default::default();
        let mut cx = semio_plugin::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, grant), semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut receipt);
        if paid.page_ready() {
            output.extend(paid.take_paid_page(&mut cx).unwrap().unwrap());
            pages += 1;
        } else if complete {
            break;
        } else {
            complete = paid.advance_paid(&large, &mut cx).unwrap();
        }
    }
    assert!(complete && pages > 1);
    assert_eq!(output, expected);
    let mut reader = quick_xml::Reader::from_str(&svg);
    let mut polygons = Vec::new();
    let mut root = false;
    loop {
        match reader.read_event().unwrap() {
            quick_xml::events::Event::Start(element) if element.name().as_ref() == b"svg" => root = true,
            quick_xml::events::Event::Empty(element) if element.name().as_ref() == b"polygon" => {
                let attribute = element.attributes().map(Result::unwrap).find(|attribute| attribute.key.as_ref() == b"points").unwrap();
                let points = std::str::from_utf8(&attribute.value).unwrap().split_whitespace().map(|point| {
                    let (x, y) = point.split_once(',').unwrap();
                    [x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap()]
                }).collect::<Vec<_>>();
                polygons.push(points);
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    assert!(root);
    let expected = fixture["states"][1]["expectedProjectedPolygons"].as_array().unwrap();
    assert_eq!(polygons.len(), expected.len() + 1);
    let door_points: Vec<[f64; 2]> = serde_json::from_value(door["expectedSvgPoints"].clone()).unwrap();
    assert_eq!(polygons.pop().unwrap(), door_points);
    for (polygon, actual) in expected.iter().zip(&polygons) {
        let points = polygon["vertices"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), -point[1].as_f64().unwrap()]).collect::<Vec<_>>();
        assert_eq!(*actual, points);
    }
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let localized = export_model(&snapshot, "model", "svg", Some(locale)).unwrap();
        assert!(localized.iter().any(|effect| matches!(effect, Effect::Notify { message } if message == fixture["notices"][key].as_str().unwrap())));
    }
    model.surfaces[0].vertices_m = vec![[0.0, 0.0, 0.0]; 4097];
    assert_eq!(download(&export_model(&snapshot, "model", "svg", None).unwrap()).1, svg.as_bytes());
    let oversized = EnergyModelSnapshot::from_model(&model).unwrap();
    assert!(export_model(&oversized, "model", "svg", None).is_err());
    let mut preview = ModelPreview::default();
    assert!(preview.advance(&oversized, 1).is_err());
}

#[test]
fn svg_preview_ignores_undrawn_single_point_for_bounds() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("preview-bounds.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut model = semio_s_plugin_energy_engine_bestest::model(ADDRESS_MODEL).unwrap();
        let mut host = model.surfaces[0].clone();
        let mut window = model.fenestrations[0].clone();
        host.vertices_m = serde_json::from_value(fixture["host"].clone()).unwrap();
        window.vertices_m = serde_json::from_value(case["window"].clone()).unwrap();
        model.surfaces = vec![host];
        model.fenestrations = vec![window];
        model.shading_surfaces.clear();
        let snapshot = EnergyModelSnapshot::from_model(&model).unwrap();
        let bytes = model_preview(&snapshot).unwrap();
        let svg = std::str::from_utf8(&bytes).unwrap();
        let mut reader = quick_xml::Reader::from_str(svg);
        let actual = loop {
            match reader.read_event().unwrap() {
                quick_xml::events::Event::Start(element) if element.name().as_ref() == b"svg" => {
                    let value = element.attributes().map(Result::unwrap).find(|attribute| attribute.key.as_ref() == b"viewBox").unwrap();
                    break std::str::from_utf8(&value.value).unwrap().split_whitespace().map(|value| value.parse::<f64>().unwrap()).collect::<Vec<_>>();
                }
                quick_xml::events::Event::Eof => panic!("missing SVG root"),
                _ => {}
            }
        };
        let expected = case["viewBox"].as_array().unwrap();
        assert_eq!(actual.len(), 4);
        for (actual, expected) in actual.iter().zip(expected) { assert!((actual - expected.as_f64().unwrap()).abs() < 1e-10, "{}", case["name"]); }
    }
    let mut model = semio_s_plugin_energy_engine_bestest::model(ADDRESS_MODEL).unwrap();
    model.fenestrations[0].vertices_m = vec![[f64::NAN, 0.0, 0.0]];
    if let Ok(snapshot) = EnergyModelSnapshot::from_model(&model) { assert!(model_preview(&snapshot).is_err()); }
}

#[test]
fn the_open_file_notice_names_each_entry_with_its_reason_in_both_languages() {
    let skipped = semio_s_artifact_energy_model_export::report::notice("idf.object.unknown-type", "Boiler:HotWater", "Main Boiler", "skipped", "übersprungen");
    let notice = crate::natural_file::report_notice(&[skipped]).expect("a lossy import is told");
    let param = |name: &str| notice.params.iter().find(|(known, _)| known == name).map(|(_, value)| value.as_str());
    assert_eq!((param("count"), param("objects.en"), param("objects.de")), (Some("1"), Some("Boiler:HotWater \"Main Boiler\": skipped"), Some("Boiler:HotWater \"Main Boiler\": übersprungen")));
    assert!(crate::natural_file::report_notice(&[]).is_none());
}

#[test]
fn export_notice_formats_only_the_visible_notes_and_preserves_the_total() {
    use std::cell::Cell;
    for count in [0, 1, 9, 10, 11, 1000] {
        let calls = Cell::new(0);
        let actual = notice_limited("Notice", count, (0..count).map(|index| { calls.set(calls.get() + 1); format!("item-{index}") }));
        assert_eq!(calls.get(), count.min(10));
        if count == 0 { assert!(actual.is_none()); continue; }
        let shown = (0..count.min(10)).map(|index| format!("item-{index}")).collect::<Vec<_>>().join("; ");
        let suffix = if count > 10 { format!(" (+{})", count - 10) } else { String::new() };
        assert!(matches!(actual, Some(Effect::Notify { message }) if message == format!("Notice: {shown}{suffix}")));
    }
}

#[test]
fn energyplus_notice_matches_full_formatting_for_weather_and_both_languages() {
    use crate::session::EnergyWeatherSource;
    let base = bestest();
    for weather in [false, true] {
        let mut document: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&base)).unwrap();
        let link = weather.then(|| EnergyWeatherSource::DenverTmy3.link().unwrap());
        document["weatherLink"] = serde_json::from_str(&semio_framework_pack_json::to_json_string(&link)).unwrap();
        let snapshot: EnergyModelSnapshot = semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for count in [0, 1, 9, 10, 11] {
            let diagnostics: Vec<_> = (0..count).map(|index| export::report::notice("idf.object.unknown-type", "Boiler:HotWater", &format!("item-{index}"), "skipped", "übersprungen")).collect();
            for locale in [Locale::En, Locale::De] {
                let mut all: Vec<_> = diagnostics.iter().map(|item| export::report::line(item, locale == Locale::De)).collect();
                if weather { all.push(say(locale, "the weather link is not part of the file", "die Wetterverknüpfung ist nicht Teil der Datei").into()); }
                let expected = notice(say(locale, "Not kept in the file", "Nicht in der Datei enthalten"), &all);
                let actual = energyplus_notice(&snapshot, &diagnostics, Some(locale));
                let message = |effect: Option<Effect>| effect.map(|effect| match effect { Effect::Notify { message } => message, _ => panic!("expected a notice") });
                assert_eq!(message(actual), message(expected));
            }
            assert!(energyplus_notice(&snapshot, &diagnostics, None).is_none());
        }
    }
}

#[test]
fn export_stems_reserve_space_for_the_extension_and_avoid_platform_devices() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/export-name.json")).unwrap();
    let suffix = law["largestSuffix"].as_str().unwrap();
    let maximum = law["maximumFilenameBytes"].as_u64().unwrap() as usize;
    for row in law["rows"].as_array().unwrap() {
        let input = row["source"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap() as usize);
        let expected = row["stem"].as_str().unwrap().repeat(row["expectedRepeat"].as_u64().unwrap() as usize);
        let stem = file_stem(&input);
        assert_eq!(stem, expected);
        assert!(stem.len() + suffix.len() <= maximum);
    }
}
