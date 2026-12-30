//! 🧪️ Runs the shipped vector-card job on the shared preview fixture.
use semio_s_artifact_layout_card::{flatten, laws::BoxServices, CardBudget, CardContent, CardFidelity, CardInput, CardPrimitive, CardTurn, CardValue, IDENTITY};
use std::io::Read;

fn main() {
    let mut source = String::new();
    std::io::stdin().read_to_string(&mut source).unwrap();
    let mut job = (semio_s_artifact_layout_card_vector::ENTRY.open)(CardInput {
        size: [16.0, 16.0],
        content: CardContent::default().with("source", CardValue::Text(source)),
        asset: None,
        fidelity: CardFidelity::Preview { pixels_per_unit: 1.0 },
    });
    let budget = CardBudget { units: 256 };
    for _ in 0..32 {
        assert!(matches!(job.step(budget, &BoxServices), CardTurn::Pending { partial: None, .. }));
    }
    for _ in 0..32 {
        match job.step(budget, &BoxServices) {
            CardTurn::Pending { .. } => {}
            CardTurn::Ready { drawing, issues } => {
                assert!(issues.is_empty());
                let primitives = flatten(&drawing, &IDENTITY);
                let [CardPrimitive::Path { path, .. }] = primitives.as_slice() else { panic!("expected one painted rectangle"); };
                println!("{:?}", path.fill.unwrap());
                return;
            }
            CardTurn::Refused { issue } => panic!("{issue:?}"),
        }
    }
    panic!("vector job did not finish in the second render");
}
