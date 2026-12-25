//! 🔬️ Behaviour of the codecs against the language-neutral fixtures.

use super::*;

const FIXTURES: &str = include_str!("../🧫️fixtures/🔣️.json");

/// 🔣️ Just enough JSON to read the fixtures.
#[derive(Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

impl Json {
    fn parse(text: &str) -> Json {
        value(&mut text.chars().peekable())
    }

    fn get(&self, key: &str) -> &Json {
        let Json::Map(m) = self else { panic!("not a map") };
        &m.iter().find(|(k, _)| k == key).unwrap_or_else(|| panic!("missing {key}")).1
    }

    fn list(&self) -> &[Json] {
        let Json::List(l) = self else { panic!("not a list") };
        l
    }

    fn number(&self) -> f64 {
        let Json::Number(n) = self else { panic!("not a number") };
        *n
    }

    fn text(&self) -> &str {
        let Json::Text(t) = self else { panic!("not text") };
        t
    }

    fn numbers(&self) -> Vec<f64> {
        self.list().iter().map(Json::number).collect()
    }
}

type Chars<'a> = std::iter::Peekable<std::str::Chars<'a>>;

fn skip(c: &mut Chars) {
    while c.next_if(|c| c.is_whitespace() || *c == ',' || *c == ':').is_some() {}
}

fn value(c: &mut Chars) -> Json {
    skip(c);
    match c.next().expect("value") {
        '"' => {
            let mut s = String::new();
            loop {
                match c.next().expect("string") {
                    '"' => return Json::Text(s),
                    '\\' => match c.next().expect("escape") {
                        'n' => s.push('\n'),
                        'r' => s.push('\r'),
                        other => s.push(other),
                    },
                    other => s.push(other),
                }
            }
        }
        '[' => {
            let mut l = Vec::new();
            loop {
                skip(c);
                if c.next_if_eq(&']').is_some() {
                    return Json::List(l);
                }
                l.push(value(c));
            }
        }
        '{' => {
            let mut m = Vec::new();
            loop {
                skip(c);
                if c.next_if_eq(&'}').is_some() {
                    return Json::Map(m);
                }
                let Json::Text(k) = value(c) else { panic!("key") };
                m.push((k, value(c)));
            }
        }
        first => {
            let mut s = String::from(first);
            while let Some(n) = c.next_if(|c| c.is_ascii_alphanumeric() || "+-.".contains(*c)) {
                s.push(n);
            }
            match s.as_str() {
                "true" => Json::Bool(true),
                "false" => Json::Bool(false),
                "null" => Json::Null,
                _ => Json::Number(s.parse().expect("number")),
            }
        }
    }
}

fn tetrahedron() -> Mesh {
    let f = Json::parse(FIXTURES);
    let t = f.get("tetrahedron");
    Mesh { positions: t.get("positions").numbers(), indices: t.get("indices").numbers().iter().map(|&v| v as u32).collect() }
}

fn corners(mesh: &Mesh) -> Vec<[[f64; 3]; 3]> {
    mesh.triangles().collect()
}

fn pose(v: &[f64]) -> Pose {
    Pose { x: v[0], y: v[1], z: v[2], qx: v[3], qy: v[4], qz: v[5], qw: v[6] }
}

fn items() -> Vec<PlacedItem> {
    Json::parse(FIXTURES)
        .get("items")
        .list()
        .iter()
        .map(|i| PlacedItem {
            part_id: i.get("partId").text().into(),
            copy: i.get("copy").number() as u32,
            label: Some(i.get("label").text().to_string()).filter(|l| !l.is_empty()),
            container_id: i.get("containerId").text().into(),
            container_copy: i.get("containerCopy").number() as u32,
            pose: pose(&i.get("pose").numbers()),
            mass: i.get("mass").number(),
            volume: i.get("volume").number(),
            centre_of_mass: i.get("centreOfMass").numbers().try_into().unwrap(),
            pinned: *i.get("pinned") == Json::Bool(true),
        })
        .collect()
}

fn report() -> Report {
    let f = Json::parse(FIXTURES);
    let containers: Vec<_> = f
        .get("containers")
        .list()
        .iter()
        .map(|c| ContainerUse {
            container_id: c.get("containerId").text().into(),
            copy: c.get("copy").number() as u32,
            volume: c.get("volume").number(),
            used_height: c.get("usedHeight").number(),
            max_mass: Some(c.get("maxMass").number()),
        })
        .collect();
    let unplaced: Vec<_> = f.get("unplaced").list().iter().map(|u| Unplaced { part_id: u.get("partId").text().into(), copy: u.get("copy").number() as u32 }).collect();
    packing_report(&items(), &containers, &unplaced).unwrap()
}

fn close(a: &Json, b: &Json) -> bool {
    match (a, b) {
        (Json::Number(a), Json::Number(b)) => (a - b).abs() < 1e-9,
        (Json::List(a), Json::List(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| close(a, b)),
        (Json::Map(a), Json::Map(b)) => a.len() == b.len() && a.iter().zip(b).all(|((k, a), (l, b))| k == l && close(a, b)),
        _ => a == b,
    }
}

#[test]
fn stl_round_trips_in_both_encodings() {
    let mesh = tetrahedron();
    for bytes in [export_stl_binary(&mesh).unwrap(), export_stl_ascii("t\nx", &mesh).unwrap().into_bytes()] {
        let back = import_stl(&bytes).unwrap();
        assert_eq!(back.positions.len(), 12);
        assert_eq!(corners(&back), corners(&mesh));
    }
}

#[test]
fn binary_stl_with_a_solid_header_is_binary() {
    let mut bytes = export_stl_binary(&tetrahedron()).unwrap();
    bytes[..5].copy_from_slice(b"solid");
    assert_eq!(import_stl(&bytes).unwrap().indices.len(), 12);
}

#[test]
fn malformed_stl_is_refused() {
    for bad in Json::parse(FIXTURES).get("badStl").list() {
        assert!(import_stl(bad.text().as_bytes()).is_err(), "{bad:?}");
    }
    let good = export_stl_binary(&tetrahedron()).unwrap();
    assert!(matches!(import_stl(&good[..good.len() - 1]), Err(CodecError::Truncated { .. })));
    let mut huge = good.clone();
    huge[80..84].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(import_stl(&huge), Err(CodecError::Truncated { .. })));
}

#[test]
fn obj_round_trips_and_triangulates_concave_polygons() {
    let f = Json::parse(FIXTURES);
    let polygon = f.get("polygon");
    let mesh = import_obj(polygon.get("obj").text().as_bytes()).unwrap();
    assert_eq!(mesh.indices.len() / 3, polygon.get("triangles").number() as usize);
    let areas: Vec<f64> = mesh.triangles().map(|[a, b, c]| cross(sub(b, a), sub(c, a))[2] / 2.0).collect();
    assert!(areas.iter().all(|&a| a > 0.0));
    assert_eq!(areas.iter().sum::<f64>(), polygon.get("area").number());
    let t = tetrahedron();
    let two = import_obj(export_obj(&[("a b", &t), ("c", &t)]).unwrap().as_bytes()).unwrap();
    assert_eq!(corners(&two), [corners(&t), corners(&t)].concat());
}

#[test]
fn malformed_obj_is_refused() {
    for bad in Json::parse(FIXTURES).get("badObj").list() {
        assert!(import_obj(bad.text().as_bytes()).is_err(), "{bad:?}");
    }
    assert_eq!(import_obj(&[0xff]), Err(CodecError::NotUtf8));
}

#[test]
fn arbitrary_damage_never_panics() {
    let t = tetrahedron();
    let seeds = [export_stl_binary(&t).unwrap(), export_stl_ascii("s", &t).unwrap().into_bytes(), export_obj(&[("o", &t)]).unwrap().into_bytes()];
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut random = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    for _ in 0..20_000 {
        let mut bytes = seeds[random(seeds.len())].clone();
        for _ in 0..=random(4) {
            let at = random(bytes.len());
            bytes[at] = b"0123456789-/ \n\\f\xff"[random(17)];
        }
        bytes.truncate(random(bytes.len()) + 1);
        for mesh in [import_stl(&bytes), import_obj(&bytes)].into_iter().flatten() {
            mesh.validate().unwrap();
        }
    }
}

#[test]
fn invalid_meshes_and_poses_are_refused() {
    let t = tetrahedron();
    let bad = Mesh { indices: vec![0, 1, 9], ..t.clone() };
    assert!(matches!(export_stl_binary(&bad), Err(CodecError::IndexOutOfRange { index: 9, .. })));
    assert!(export_obj(&[("x", &Mesh { positions: vec![f64::NAN; 3], indices: vec![] })]).is_err());
    assert_eq!(t.placed(&Pose { qw: 0.0, ..Pose::IDENTITY }), Err(CodecError::InvalidPose));
    let part = [Part3mf { name: "t", mesh: &t }];
    assert!(matches!(export_3mf(&part, &[Item3mf { part: 1, pose: Pose::IDENTITY }]), Err(CodecError::UnknownPart { at: 0 })));
    assert!(matches!(packing_report(&items(), &[], &[]), Err(CodecError::UnknownContainer { at: 0 })));
    assert!(CodecError::Empty.message(Locale::De).contains("Dreiecke"));
}

#[test]
fn placement_rotates_then_translates() {
    let f = Json::parse(FIXTURES);
    let p = f.get("placement");
    let world = pose(&p.get("pose").numbers()).apply(p.get("local").numbers().try_into().unwrap()).unwrap();
    for (a, b) in world.iter().zip(p.get("world").numbers()) {
        assert!((a - b).abs() < 1e-9);
    }
}

#[test]
fn threemf_is_a_deterministic_zip() {
    assert_eq!(threemf::crc32(b"123456789"), 0xcbf4_3926);
    let t = tetrahedron();
    let build = || export_3mf(&[Part3mf { name: "a<&\"", mesh: &t }], &[Item3mf { part: 0, pose: Pose::IDENTITY }]).unwrap();
    assert_eq!(build(), build());
    assert_eq!(&build()[..4], b"PK\x03\x04");
}

#[test]
fn packing_list_and_report_match_the_fixtures_in_both_languages() {
    let f = Json::parse(FIXTURES);
    assert!(close(&Json::parse(&report_json(&report())), f.get("report")), "{}", report_json(&report()));
    let en = export_packing_csv(&items(), Locale::En).unwrap();
    let de = export_packing_csv(&items(), Locale::De).unwrap();
    assert!(en.starts_with("part,copy,") && de.starts_with("Teil,Kopie,"));
    assert!(en.contains("\"Kiste, \"\"A\"\"\"") && en.contains("'=SUM(A1)") && en.ends_with(",no\r\n") && de.ends_with(",nein\r\n"));
    let (en, de) = (report_text(&report(), Locale::En), report_text(&report(), Locale::De));
    assert!(en.contains("Fill rate: 50.0 %") && en.contains("(exceeds limit)") && en.contains("big #1"));
    assert!(de.contains("Füllgrad: 50,0 %") && de.contains("(über dem Grenzwert)") && de.contains("Gesamtmasse: 8,000 kg"));
}

#[test]
fn third_party_oracle_exchange() {
    let Ok(dir) = std::env::var("NEST_ORACLE_DIR") else { return };
    let dir = std::path::Path::new(&dir);
    let t = tetrahedron();
    for (name, load) in [("three-binary.stl", import_stl as fn(&[u8]) -> _), ("three-ascii.stl", import_stl), ("three.obj", import_obj)] {
        let back: Mesh = load(&std::fs::read(dir.join(name)).unwrap()).unwrap();
        assert_eq!(corners(&back), corners(&t), "{name}");
    }
    let f = Json::parse(FIXTURES);
    let placed = pose(&f.get("placement").get("pose").numbers());
    let write = |name: &str, bytes: &[u8]| std::fs::write(dir.join(name), bytes).unwrap();
    write("ours-binary.stl", &export_stl_binary(&t).unwrap());
    write("ours-ascii.stl", export_stl_ascii("tetrahedron", &t).unwrap().as_bytes());
    write("ours.obj", export_obj(&[("tetrahedron", &t)]).unwrap().as_bytes());
    write("ours-polygon.obj", export_obj(&[("l", &import_obj(f.get("polygon").get("obj").text().as_bytes()).unwrap())]).unwrap().as_bytes());
    write("ours.3mf", &export_3mf(&[Part3mf { name: "Teil <ä>", mesh: &t }], &[Item3mf { part: 0, pose: placed }]).unwrap());
    let world: Vec<String> = t.placed(&placed).unwrap().positions.iter().map(f64::to_string).collect();
    write("ours-world.json", format!("[{}]", world.join(",")).as_bytes());
    write("ours.csv", export_packing_csv(&items(), Locale::De).unwrap().as_bytes());
    write("ours-report.json", report_json(&report()).as_bytes());
}
