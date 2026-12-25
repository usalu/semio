//! ⏱️ Times region booleans as BIM uses them: the calculation, the accounting around it, and one unaccounted run of the same job.
use super::*;
use semio_framework_2d_retire::BlockingTurns;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Tally {
    turns: u64,
    inside: Duration,
    around: Duration,
}

struct Timed {
    inner: BlockingTurns,
    advance: Tally,
    retire: Tally,
}

impl EffectTurns for Timed {
    fn turn<R>(&mut self, grant: RetainedCloneGrant, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> Result<R, ValueError> {
        let mut inside = Duration::ZERO;
        let start = Instant::now();
        let output = self.inner.turn(grant, |effect: &mut RetainedAllocationEffect<'_>| {
            let start = Instant::now();
            let output = operation(effect);
            inside = start.elapsed();
            output
        });
        let total = start.elapsed();
        let tally = if grant.maximum_items > 1 { &mut self.advance } else { &mut self.retire };
        tally.turns += 1;
        tally.inside += inside;
        tally.around += total.saturating_sub(inside);
        output
    }
}

fn plain(operation: BooleanOperation, subject: &[Region], clip: &[Region]) -> (Duration, Vec<Region>) {
    let mut operands = vec![operand(subject), operand(clip)];
    let start = Instant::now();
    let magnitude = operands.iter().flat_map(|o| o.contours.iter().flatten()).fold(0.0f64, |m, p| m.max(p[0].abs()).max(p[1].abs()));
    for (operand, regions) in operands.iter_mut().zip([subject, clip]) {
        if regions.len() > 1 {
            if let Some(contours) = cancel_opposite_edges(&operand.contours) {
                operand.contours = contours;
            }
        }
    }
    let mut job = BooleanJob::new(BooleanInput { operation, operands, epsilon: 1e-8f64.max(magnitude * f64::EPSILON * 32.0), max_edges: 262144, max_parameters: 1048576, max_atomic_edges: 262144, max_segments: 327680, max_work: 1_000_000_000 });
    BlockingTurns::new(1 << 40)
        .turn(CEILING, |effect: &mut RetainedAllocationEffect<'_>| loop {
            *effect.actual() = None;
            let progress = job.advance(GRANT, &mut RetainedWorkLedger::new(effect.grant()), effect).expect("plain advance");
            if progress.done {
                break;
            }
            assert!(job.last_turn_work() > 0, "plain advance stalled");
        })
        .expect("plain turn");
    let regions = regions_from_path(job.result().expect("plain result"));
    let elapsed = start.elapsed();
    job.into_retirement().0.owner.abandon();
    (elapsed, regions)
}

fn bits(regions: &[Region]) -> Vec<u64> {
    regions.iter().flat_map(|r| std::iter::once(&r.outer).chain(r.holes.iter())).flat_map(|ring| std::iter::once(ring.len() as u64).chain(ring.iter().flat_map(|p| [p[0].to_bits(), p[1].to_bits()]))).collect()
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Region {
    Region::new(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]], &[])
}

fn rooms(walls: usize) -> (Vec<Region>, Vec<Region>) {
    let side = (walls as f64 / 2.0).sqrt().ceil() as usize;
    let extent = side as f64 * 4.0 + 1.0;
    let walls = (0..walls)
        .map(|i| {
            let (x, y) = (((i / 2) % side) as f64 * 4.0, ((i / 2) / side) as f64 * 4.0);
            if i % 2 == 0 { rect(x - 0.1, y - 0.1, x + 4.1, y + 0.1) } else { rect(x - 0.1, y - 0.1, x + 0.1, y + 4.1) }
        })
        .collect();
    (vec![rect(-1.0, -1.0, extent, extent)], walls)
}

fn section(elements: usize) -> Vec<Region> {
    (0..elements).map(|i| rect(i as f64 * 0.25, (i % 5) as f64 * 0.5, i as f64 * 0.25 + 0.4, 3.0 + (i % 3) as f64 * 0.5)).collect()
}

fn measure(name: &str, operation: BooleanOperation, subject: &[Region], clip: &[Region]) {
    let mut turns = Timed { inner: BlockingTurns::new(1 << 24), advance: Tally::default(), retire: Tally::default() };
    let start = Instant::now();
    let regions = region_boolean(operation, subject, clip, &mut |_| true, &mut turns).expect("accounted boolean");
    let total = start.elapsed();
    let (unaccounted, expected) = plain(operation, subject, clip);
    assert_eq!(bits(&regions), bits(&expected), "{name}: accounting changed the result");
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    println!(
        "{name}: total {:.2} ms | calculation {:.2} ms | around advance {:.2} ms in {} turns | retirement {:.2} ms in closure + {:.2} ms around in {} turns | plain {:.2} ms",
        ms(total), ms(turns.advance.inside), ms(turns.advance.around), turns.advance.turns, ms(turns.retire.inside), ms(turns.retire.around), turns.retire.turns, ms(unaccounted)
    );
}

/// ⏱️ `--release -- --ignored --nocapture`; prints one line per case and fails only if accounting changes a result.
#[test]
#[ignore = "benchmark"]
fn region_turns_benchmark() {
    for walls in [20, 100, 500] {
        let (floor, walls_of) = rooms(walls);
        measure(&format!("rooms {walls} walls"), BooleanOperation::Difference, &floor, &walls_of);
    }
    measure("section 200 elements", BooleanOperation::Union, &section(200), &[]);
}
