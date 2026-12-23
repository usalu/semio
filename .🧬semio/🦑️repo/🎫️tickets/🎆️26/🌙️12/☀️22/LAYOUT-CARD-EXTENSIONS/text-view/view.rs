//! 👁️ Renders every text card fixture with the real outlines of the engine's four faces: view <glyphs.tsv> <out-folder>.

use semio_s_artifact_layout_card::*;
use std::collections::HashMap;

struct Face {
    ascent: f64,
    descent: f64,
    glyphs: HashMap<char, (f64, Vec<CardSegment>)>,
}

struct Fonts(HashMap<String, Face>);

impl CardServices for Fonts {
    fn outline(&self, text: &str, family: &str, size: f64) -> Option<CardOutline> {
        let face = self.0.get(family)?;
        let scale = size / 1000.0;
        let mut outline = CardOutline { ascent: face.ascent * scale, descent: face.descent * scale, ..CardOutline::default() };
        for character in text.chars() {
            let (advance, segments) = face.glyphs.get(&character)?;
            let at = outline.advance;
            outline.segments.extend(segments.iter().map(|segment| segment.map(|point| [at + point[0] * scale, point[1] * scale])));
            outline.advance += advance * scale;
        }
        Some(outline)
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let mut fonts = HashMap::new();
    let mut current = String::new();
    for line in std::fs::read_to_string(&arguments[1]).unwrap().split('\n') {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts[0] == "F" {
            current = parts[1].to_string();
            fonts.insert(current.clone(), Face { ascent: parts[2].parse().unwrap(), descent: parts[3].parse().unwrap(), glyphs: HashMap::new() });
        } else {
            let segments = parts[3].split(';').filter(|step| !step.is_empty()).map(|step| {
                let mut words = step.split(' ');
                let name = words.next().unwrap();
                let v: Vec<f64> = words.map(|word| word.parse().unwrap()).collect();
                match name {
                    "M" => CardSegment::Move { to: [v[0], v[1]] },
                    "L" => CardSegment::Line { to: [v[0], v[1]] },
                    "Q" => CardSegment::Quad { ctrl: [v[0], v[1]], to: [v[2], v[3]] },
                    "C" => CardSegment::Cubic { ctrl1: [v[0], v[1]], ctrl2: [v[2], v[3]], to: [v[4], v[5]] },
                    _ => CardSegment::Close,
                }
            }).collect();
            let character = char::from_u32(parts[1].parse().unwrap()).unwrap();
            fonts.get_mut(&current).unwrap().glyphs.insert(character, (parts[2].parse().unwrap(), segments));
        }
    }
    let fonts = Fonts(fonts);
    let cases = CardContent::parse(include_str!(env!("CASES")).trim()).unwrap();
    for (name, content) in cases.iter() {
        let CardValue::Text(content) = content else { panic!("{name}") };
        let entry = semio_s_artifact_layout_card_text::ENTRY;
        let job = (entry.open)(CardInput { size: if name == "every construct" { [240.0, 360.0] } else { [240.0, 160.0] }, content: CardContent::parse(content).unwrap(), asset: None, fidelity: CardFidelity::Exact { pixels_per_unit: 4.0 } });
        let started = std::time::Instant::now();
        let Some(CardTurn::Ready { drawing, issues }) = run(job, 64, &fonts, |_, _| true) else { panic!("{name}") };
        println!("{name}: {:?} {:?}", started.elapsed(), issues.iter().map(|issue| issue.code).collect::<Vec<_>>());
        std::fs::write(format!("{}/{name}.svg", arguments[2]), laws::svg(&drawing)).unwrap();
    }
}
