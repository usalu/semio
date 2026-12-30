//! 🗃️ The finite-element section analysis of the mechanics kernel, solved once per outline: every window evaluates the document itself, and rows, drawings and remedies ask for the same outline.

use super::loc;
use semio_s_plugin_norm_compliance::{CheckBuilder, CheckStatus, Remedy, SubjectRef};
use semio_s_plugin_norm_mechanics::{analyse_section_with, Control, Material, SectionConstants, SectionOptions};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError};

type Solution = Arc<OnceLock<Option<SectionConstants>>>;

/// 🔢️ The most outlines kept; beyond it the store starts again.
const KEPT: usize = 256;

/// 📏️ The most mesh edges along an outline. A HEB 240 needs 395 with four cells across the wall and keeps its mesh; a more slender outline gets longer edges, which changes I_t of girders up to 3 m by 0.1 % and leaves about 15 000 triangles in one attempt instead of up to 137 000 in five.
const EDGES: f64 = 500.0;

/// 🔢️ The triangles after which the refinement of such an outline stops; it can end at two to three times as many.
const COARSE_TRIANGLES: usize = 12_000;

/// 🚫️ The most edges an outline may need with four cells across the wall, about a plate of 10 mm and 125 m. Beyond it the polar moment is so much larger than I_t that their difference is only rounding: a plate of 1000 km gives 168 or -214 m⁴ instead of 0.3 m⁴.
const SLENDEREST: f64 = 100_000.0;

static SOLVED: LazyLock<Mutex<HashMap<Vec<u64>, Solution>>> = LazyLock::new(Default::default);

fn key(outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> Vec<u64> {
    std::iter::once(outer).chain(holes.iter().map(Vec::as_slice)).flat_map(|ring| std::iter::once(ring.len() as u64).chain(ring.iter().flatten().map(|value| value.to_bits()))).collect()
}

/// 📏️ The perimeter (m) and the edge length (m) of four cells across the mean wall.
fn perimeter_and_edge(outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> (f64, f64) {
    let sides = |ring: &[[f64; 2]]| ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| (*a, *b)).collect::<Vec<_>>();
    let area = |ring: &[[f64; 2]]| (sides(ring).iter().map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0).abs();
    let length = |ring: &[[f64; 2]]| sides(ring).iter().map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1])).sum::<f64>();
    let perimeter = length(outer) + holes.iter().map(|hole| length(hole)).sum::<f64>();
    (perimeter, 2.0 * (area(outer) - holes.iter().map(|hole| area(hole)).sum::<f64>()) / perimeter / SectionOptions::standard().cells_across_wall)
}

fn mesh_options(outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> SectionOptions {
    let (perimeter, edge) = perimeter_and_edge(outer, holes);
    let standard = SectionOptions::standard();
    if perimeter / EDGES > edge { SectionOptions { max_edge: perimeter / EDGES, max_triangles: COARSE_TRIANGLES, ..standard } } else { standard }
}

/// 🚫️ Whether the walls of an outline are too thin for its size to be analysed, see [`SLENDEREST`].
pub fn too_slender(outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> bool {
    let (perimeter, edge) = perimeter_and_edge(outer, holes);
    perimeter > SLENDEREST * edge
}

/// 🗃️ Section constants of a steel outline with its holes (m); a second caller of the same outline waits for the first solution, `None` for an outline the kernel refuses or that is [`too_slender`].
pub fn steel_outline(outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> Option<SectionConstants> {
    if too_slender(outer, holes) {
        return None;
    }
    let key = key(outer, holes);
    let solution = {
        let mut store = SOLVED.lock().unwrap_or_else(PoisonError::into_inner);
        if store.len() >= KEPT && !store.contains_key(&key) {
            store.clear();
        }
        store.entry(key).or_default().clone()
    };
    let steel = Material { id: "steel".into(), e: 210.0e9, g: 81.0e9, rho: 7850.0 };
    solution.get_or_init(|| analyse_section_with(outer, holes, &steel, &mesh_options(outer, holes), &Control::none()).ok()).clone()
}

/// 📏️ A dimension of an outline: the field, its English and its German name.
pub type Size = (&'static str, &'static str, &'static str);

/// 📝️ The names of the dimensions in one language, for a sentence.
pub fn listed(sizes: &[Size], german: bool) -> String {
    sizes.iter().map(|(_, en, de)| if german { *de } else { *en }).collect::<Vec<_>>().join(", ")
}

/// 🔧️ Asks for every dimension of the outline of one row.
pub fn asked(check: CheckBuilder, collection: &str, row: &str, sizes: &[Size]) -> CheckBuilder {
    sizes.iter().fold(check, |check, (leaf, en, de)| check.remedy(Remedy::advisory(SubjectRef::new(row, format!("{collection}[id={row}].{leaf}"), loc(en, de)), loc(&format!("Check the {en}."), &format!("Bitte prüfen: {de}.")))))
}

/// 🚧️ Leaves the check of a row open whose outline [`steel_outline`] refuses, and names its dimensions.
pub fn unsolved(check: CheckBuilder, collection: &str, row: &str, sizes: &[Size]) -> CheckBuilder {
    let explanation = loc(
        &format!("Not calculated, because the walls are too thin for the size of the section or its dimensions do not fit together: {}.", listed(sizes, false)),
        &format!("Nicht berechnet, weil die Wände für die Größe des Querschnitts zu dünn sind oder seine Abmessungen nicht zusammenpassen: {}.", listed(sizes, true)),
    );
    asked(check.explanation(explanation).status(CheckStatus::UnverifiedBasis), collection, row, sizes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_plugin_norm_mechanics::{analyse_section, section::profiles};

    #[test]
    fn a_rolled_section_keeps_the_mesh_of_the_kernel() {
        for (outer, holes) in [profiles::i_section(0.24, 0.24, 0.017, 0.01, 0.0, 1), profiles::channel_section(0.3, 0.1, 0.0165, 0.01, 0.0, 1)] {
            assert_eq!(mesh_options(&outer, &holes), SectionOptions::standard());
        }
    }

    /// 🔢️ One wrong entry in a section of 240 mm or a chord of 300 mm: the analysis either stays within 40 000 triangles, five times those of a HEB 240 at most, or is refused before any mesh is made.
    #[test]
    fn no_entry_makes_the_mesh_large() {
        let (i, channel) = (|h: f64, b: f64, tf: f64| profiles::i_section(h, b, tf, 0.01, 0.0, 1), |h: f64| profiles::channel_section(h, 0.1, 0.0165, 0.01, 0.0, 1));
        for (outer, holes) in [i(3.0, 0.24, 0.017), i(100.0, 0.24, 0.017), i(0.24, 3.0, 0.017), i(0.24, 0.24, 1.0e-6), i(0.24, 0.24, 1.0e-3), channel(3.0)] {
            let solved = steel_outline(&outer, &holes).expect("a section");
            assert!(solved.triangles <= 40_000 && solved.j > 0.0, "{outer:?}: {} triangles, I_t {}", solved.triangles, solved.j);
        }
        for (outer, holes) in [i(1.0e6, 0.24, 0.017), i(0.24, 1.0e6, 0.017), channel(1.0e6)] {
            assert!(too_slender(&outer, &holes) && steel_outline(&outer, &holes).is_none(), "{outer:?}");
        }
    }

    /// 🌀️ I_t of a girder 3000 × 500 × 12 × 30 mm against an own six-node analysis in Python with the fine mesh of 87 543 triangles.
    #[test]
    fn the_longer_edges_keep_the_torsion_constant_of_a_plate_girder() {
        let (outer, holes) = profiles::i_section(3.0, 0.5, 0.03, 0.012, 0.0, 1);
        let solved = steel_outline(&outer, &holes).expect("girder");
        assert!((solved.j / 1.0416e-5 - 1.0).abs() < 3.0e-3, "{}", solved.j);
    }

    #[test]
    fn an_outline_is_solved_once_and_equals_the_kernel() {
        let outer = [[0.0, 0.0], [0.0371, 0.0], [0.0371, 0.1], [0.0, 0.1]];
        let steel = Material { id: "steel".into(), e: 210.0e9, g: 81.0e9, rho: 7850.0 };
        let direct = analyse_section(&outer, &[], &steel).expect("rectangle");
        let first = steel_outline(&outer, &[]).expect("rectangle");
        assert_eq!((first.j, first.iw, first.area), (direct.j, direct.iw, direct.area));
        let store = SOLVED.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = store.get(&key(&outer, &[])).and_then(|solution| solution.get()).and_then(Option::as_ref).map(|c| c.j);
        assert_eq!(kept, Some(first.j));
    }

    #[test]
    fn outlines_that_differ_in_one_number_or_in_their_holes_have_their_own_keys() {
        let (a, b) = ([[0.0, 0.0], [0.1, 0.0], [0.1, 0.1]], [[0.0, 0.0], [0.1, 0.0], [0.1, 0.100001]]);
        assert_ne!(key(&a, &[]), key(&b, &[]));
        assert_ne!(key(&a, &[]), key(&a, &[b.to_vec()]));
    }
}
