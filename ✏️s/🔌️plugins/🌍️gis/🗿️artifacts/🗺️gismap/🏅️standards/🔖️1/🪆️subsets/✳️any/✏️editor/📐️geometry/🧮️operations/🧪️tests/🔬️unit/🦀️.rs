//! 🧪️ The language-neutral geometry cases; the TypeScript suite next to this one reproduces them with third-party libraries.

use super::*;

#[derive(Debug)]
enum Json {
    Text(String),
    Number(f64),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

/// 📖️ Reads the fixture subset of JSON, so that the module's tests need nothing but the module.
fn read(text: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Json {
    while text.next_if(|next| next.is_whitespace() || matches!(next, ',' | ':')).is_some() {}
    let closed = |text: &mut std::iter::Peekable<std::str::Chars<'_>>, end: char| {
        while text.next_if(|next| next.is_whitespace() || *next == ',').is_some() {}
        text.next_if_eq(&end).is_some()
    };
    match text.next().expect("value") {
        '"' => Json::Text(std::iter::from_fn(|| text.next().filter(|next| *next != '"')).collect()),
        '[' => Json::List(std::iter::from_fn(|| (!closed(text, ']')).then(|| read(text))).collect()),
        '{' => Json::Map(std::iter::from_fn(|| {
            (!closed(text, '}')).then(|| {
                let Json::Text(key) = read(text) else { panic!("key") };
                (key, read(text))
            })
        })
        .collect()),
        first => {
            let mut number = first.to_string();
            while let Some(next) = text.next_if(|next| next.is_ascii_digit() || matches!(next, '.' | '-' | '+' | 'e')) {
                number.push(next);
            }
            Json::Number(number.parse().expect("number"))
        }
    }
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Map(entries) => entries.iter().find(|(name, _)| name == key).map(|(_, value)| value),
            _ => None,
        }
    }
    fn list(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            _ => panic!("list expected, found {self:?}"),
        }
    }
    fn number(&self) -> f64 {
        match self {
            Json::Number(number) => *number,
            _ => panic!("number expected, found {self:?}"),
        }
    }
    fn text(&self) -> &str {
        match self {
            Json::Text(text) => text,
            _ => panic!("text expected, found {self:?}"),
        }
    }
}

fn lon_lat(value: &Json) -> LonLat {
    [value.list()[0].number(), value.list()[1].number()]
}

fn path(value: &Json) -> Vec<LonLat> {
    value.list().iter().map(lon_lat).collect()
}

fn shape(value: &Json) -> Shape {
    Shape { outer: path(value.get("ring").expect("ring")), holes: value.get("holes").map_or_else(Vec::new, |holes| holes.list().iter().map(path).collect()) }
}

fn geometry(value: &Json) -> Geometry {
    match (value.get("point"), value.get("line")) {
        (Some(point), _) => Geometry::Point(lon_lat(point)),
        (_, Some(line)) => Geometry::Line(path(line)),
        _ => Geometry::Area(shape(value)),
    }
}

fn operation(case: &Json) -> Operation {
    let metres = case.get("metres").map_or(0.0, Json::number);
    match case.get("operation").expect("operation").text() {
        "buffer" => Operation::Buffer(metres),
        "simplify" => Operation::Simplify(metres),
        "hull" => Operation::Hull,
        "centroid" => Operation::Centroid,
        "union" => Operation::Union,
        "intersection" => Operation::Intersection,
        "difference" => Operation::Difference,
        other => panic!("unknown operation {other}"),
    }
}

fn assert_path(found: &[LonLat], expected: &[LonLat], name: &str) {
    assert_eq!(found.len(), expected.len(), "{name}: {found:?} is not {expected:?}");
    for (found, expected) in found.iter().zip(expected) {
        assert!((found[0] - expected[0]).abs() < 1e-6 && (found[1] - expected[1]).abs() < 1e-6, "{name}: {found:?} is not {expected:?}");
    }
}

#[test]
fn operations_follow_the_neutral_fixture() {
    let fixture = read(&mut include_str!("../🧫️fixtures/🔣️.json").chars().peekable());
    for case in fixture.get("cases").expect("cases").list() {
        let name = case.get("name").expect("name").text();
        let input: Vec<Geometry> = case.get("input").expect("input").list().iter().map(geometry).collect();
        let expected = case.get("expect").expect("expect");
        match run(operation(case), &input) {
            Err(refusal) => assert_eq!(format!("{refusal:?}"), expected.get("refusal").map_or("a result", Json::text), "{name}"),
            Ok(Output::Regions(shapes)) => {
                let expected: Vec<Shape> = expected.get("regions").expect(name).list().iter().map(shape).collect();
                assert_eq!(shapes.len(), expected.len(), "{name}");
                for (found, expected) in shapes.iter().zip(&expected) {
                    assert_path(&found.outer, &expected.outer, name);
                    assert_eq!(found.holes.len(), expected.holes.len(), "{name}");
                    found.holes.iter().zip(&expected.holes).for_each(|(found, expected)| assert_path(found, expected, name));
                }
            }
            Ok(Output::Positions(positions)) => {
                let expected = expected.get("positions").expect(name).list();
                assert_eq!(positions.len(), expected.len(), "{name}");
                for ((source, place), row) in positions.iter().zip(expected) {
                    assert_eq!(*source as f64, row.list()[0].number(), "{name}");
                    assert_path(&[*place], &[[row.list()[1].number(), row.list()[2].number()]], name);
                }
            }
            Ok(Output::Retained(retained)) => {
                let expected: Vec<(usize, Vec<Vec<usize>>)> = expected.get("retained").expect(name).list().iter().map(|row| (row.list()[0].number() as usize, row.list()[1].list().iter().map(|ring| ring.list().iter().map(|index| index.number() as usize).collect()).collect())).collect();
                assert_eq!(retained, expected, "{name}");
            }
        }
    }
}

#[test]
fn bounds_are_refused_and_large_work_runs_in_steps() {
    let line = |count: usize| Geometry::Line((0..count).map(|at| [8.0 + at as f64 * 2e-4, 47.0 + (at as f64 * 0.05).sin() * 0.01]).collect());
    assert_eq!(run(Operation::Hull, &[line(MAX_VERTICES + 1)]), Err(Refusal::TooManyVertices));
    assert_eq!(run(Operation::Buffer(0.0), &[line(2)]), Err(Refusal::Distance));
    assert_eq!(run(Operation::Buffer(100.0), &[Geometry::Point([0.0, 89.9999])]), Err(Refusal::Extent));
    assert_eq!(run(Operation::Hull, &[]), Err(Refusal::Selection));
    let mut task = Task::new(Operation::Buffer(50.0), &[line(300)]).expect("task");
    let mut steps = 1;
    while task.step(500).expect("step").is_none() {
        steps += 1;
    }
    assert!(steps > 5, "{steps}");
}
