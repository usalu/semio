//! ⏱️ Drags one card on a page of 200 cards and prints the milliseconds of the card stage of one render: lend every card's
//! drawing, serialise its canvas nodes and join them into the scene string, the calls `LayoutRenderWork` makes per card.
//! Run through card-drag-bench.sh.

use card_host::contract::*;
use card_host::{canvas, CardHost, CardKey, CARD_CACHE_BYTES};

struct Picture;

impl CardJob for Picture {
    fn step(&mut self, _: CardBudget, _: &dyn CardServices) -> CardTurn {
        let image = CardImage { at: [0.0, 0.0], size: [160.0, 120.0], columns: 400, rows: 300, pixels: vec![127; 480_000] };
        CardTurn::Ready { drawing: CardDrawing { size: [160.0, 120.0], nodes: vec![CardNode::Image(image)] }, issues: Vec::new() }
    }
}

static DESCRIPTOR: CardDescriptor = CardDescriptor { kind: "picture", label: CardLabel { en: "Picture", de: "Bild" }, description: CardLabel { en: "Picture", de: "Bild" }, icon: "image", default_size: [160.0, 120.0], fields: &[], media: &[] };
static PICTURE: CardEntry = CardEntry { descriptor: &DESCRIPTOR, open: |_| Box::new(Picture) };

fn lookup(kind: &str) -> Option<&'static CardEntry> {
    if kind == "picture" { Some(&PICTURE) } else { semio_s_artifact_layout_card_registry::entry(kind) }
}

/// 🗜️ Stands in for the PNG encoder, which runs once per drawing in both versions: a file of 150 kB.
fn png(_: u32, _: u32, pixels: &[u8]) -> Option<Vec<u8>> {
    Some(pixels[..150_000].to_vec())
}

fn main() {
    for pictures in [0usize, 20] {
        let mut host = CardHost::new(lookup, CARD_CACHE_BYTES);
        let cards: Vec<(String, CardKey)> = (0..200)
            .map(|card| {
                let kind = if card < pictures { "picture" } else { "shape" };
                (format!("card-{card}"), CardKey::preview(kind, "{}", card as u64, [160.0, 120.0], 2.0))
            })
            .collect();
        let services = card_host::contract::laws::BoxServices;
        let mut render = |dragged: f64| {
            #[cfg(after)]
            host.begin_pass();
            let mut scene = String::from("[");
            for (at, (id, key)) in cards.iter().enumerate() {
                let finished = host.advance(key, || None, card_host::CARD_TURN_UNITS, &services).finished.expect("drawn");
                let x = if at == 0 { dragged } else { at as f64 };
                let nodes = canvas::layers(id, &finished, [x, 20.0, 160.0, 120.0], 0.0, png);
                scene.push_str(&nodes.join(","));
                scene.push(',');
            }
            std::hint::black_box(scene).len()
        };
        let bytes = render(0.0);
        const STEPS: u32 = 200;
        let started = std::time::Instant::now();
        (1..=STEPS).for_each(|step| {
            render(f64::from(step));
        });
        println!("200 cards, {pictures} pictures, scene {:.1} MB: {:.3} ms per drag step ({} steps, rustc -O)", bytes as f64 / 1e6, started.elapsed().as_secs_f64() * 1e3 / f64::from(STEPS), STEPS);
    }
}
