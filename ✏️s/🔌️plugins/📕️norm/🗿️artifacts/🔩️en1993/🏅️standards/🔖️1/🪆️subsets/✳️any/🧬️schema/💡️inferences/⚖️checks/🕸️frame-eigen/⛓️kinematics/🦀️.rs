//! ⛓️ Kinematics of the planar frame: whether its joints can move without straining a bar. The test uses the geometry, the supports and the hinges only, so no stiffness value and no conditioning of the equations influences it.

use semio_s_artifact_norm_en1993_model::{En1993Snapshot, FrameBar, FrameBarRelease, FrameNodeSupport};

const RANK_TOLERANCE: f64 = 1e-9;

/// 🧭️ The direction in which a joint of a mechanism moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Horizontal,
    Vertical,
}

/// ⛓️ A motion of the frame that strains no bar: the joint that moves most and its main direction.
#[derive(Clone, Debug, PartialEq)]
pub struct Mechanism {
    pub node: String,
    pub direction: Direction,
}

/// 🔩️ One change that removes the mechanism: the support of a joint or a bar end without its hinge.
#[derive(Clone, Debug, PartialEq)]
pub enum Fixity {
    Support { node: String, current: FrameNodeSupport, options: Vec<FrameNodeSupport> },
    RigidEnd { bar: String, at_start: bool },
}

fn held(support: FrameNodeSupport) -> [bool; 3] {
    match support {
        FrameNodeSupport::Free => [false; 3],
        FrameNodeSupport::Roller => [false, true, false],
        FrameNodeSupport::Pinned => [true, true, false],
        FrameNodeSupport::Fixed => [true; 3],
    }
}

fn ends(bar: &FrameBar) -> [(&str, FrameBarRelease); 2] {
    [(bar.start_node_id.as_str(), bar.release_start), (bar.end_node_id.as_str(), bar.release_end)]
}

/// ⛓️ The mechanism of the frame, if there is one: a zero motion of the bar extensions, of the end rotations of rigid and semi-rigid bar ends against the chord and of the supported directions. `None` also for a frame with a missing node or a bar without length, which the reference checks report.
pub fn mechanism(document: &En1993Snapshot) -> Option<Mechanism> {
    let nodes = &document.frame_nodes;
    let at = |id: &str| nodes.iter().position(|n| n.id == id);
    let mut bars = Vec::new();
    for bar in &document.frame_bars {
        let (i, j) = (at(&bar.start_node_id)?, at(&bar.end_node_id)?);
        let (dx, dz) = (nodes[j].x - nodes[i].x, nodes[j].z - nodes[i].z);
        let length = dx.hypot(dz);
        if !(length > 0.0 && length.is_finite()) {
            return None;
        }
        bars.push((bar, i, j, dx / length, dz / length, length));
    }
    let reference = bars.iter().map(|b| b.5).fold(0.0, f64::max);
    let mut rows: Vec<Vec<f64>> = Vec::new();
    let mut used = vec![false; 3 * nodes.len()];
    for &(bar, i, j, c, s, length) in &bars {
        [i, j].iter().for_each(|n| used[3 * n..3 * n + 2].fill(true));
        let mut stretch = vec![0.0; used.len()];
        for (n, sign) in [(i, -1.0), (j, 1.0)] {
            stretch[3 * n] = sign * c;
            stretch[3 * n + 1] = sign * s;
        }
        rows.push(stretch);
        for (n, (_, release)) in [i, j].into_iter().zip(ends(bar)) {
            if release == FrameBarRelease::Pinned {
                continue;
            }
            used[3 * n + 2] = true;
            let mut turn = vec![0.0; used.len()];
            for (m, sign) in [(i, 1.0), (j, -1.0)] {
                turn[3 * m] = -sign * s;
                turn[3 * m + 1] = sign * c;
            }
            turn[3 * n + 2] = length / reference;
            rows.push(turn);
        }
    }
    let free: Vec<usize> = (0..used.len()).filter(|&d| used[d] && !held(nodes[d / 3].support)[d % 3]).collect();
    let mut rows: Vec<Vec<f64>> = rows.iter().map(|row| free.iter().map(|&d| row[d]).collect()).collect();
    let motion = null_motion(&mut rows, free.len())?;
    let translations = free.iter().zip(&motion).filter(|(d, _)| **d % 3 != 2);
    let (dof, _) = translations.fold((None, 1e-9), |best: (Option<usize>, f64), (&d, v)| if v.abs() > best.1 * (1.0 + 1e-6) { (Some(d), v.abs()) } else { best });
    dof.map(|d| Mechanism { node: nodes[d / 3].id.clone(), direction: if d % 3 == 0 { Direction::Horizontal } else { Direction::Vertical } })
}

/// 🧮️ One nontrivial solution of `rows · x = 0` by elimination with full pivoting, `None` when the rows hold every unknown.
fn null_motion(rows: &mut [Vec<f64>], width: usize) -> Option<Vec<f64>> {
    let mut pivots: Vec<usize> = Vec::new();
    while pivots.len() < width.min(rows.len()) {
        let top = pivots.len();
        let (mut row, mut column, mut largest) = (top, 0, 0.0);
        for (r, values) in rows.iter().enumerate().skip(top) {
            for (c, value) in values.iter().enumerate() {
                if value.abs() > largest {
                    (row, column, largest) = (r, c, value.abs());
                }
            }
        }
        if largest <= RANK_TOLERANCE {
            break;
        }
        rows.swap(top, row);
        let pivot = rows[top][column];
        rows[top].iter_mut().for_each(|v| *v /= pivot);
        let base = rows[top].clone();
        for (_, other) in rows.iter_mut().enumerate().filter(|(r, _)| *r != top) {
            let factor = other[column];
            other.iter_mut().zip(&base).for_each(|(v, b)| *v -= factor * b);
            other[column] = 0.0;
        }
        pivots.push(column);
    }
    let open = (0..width).find(|c| !pivots.contains(c))?;
    let mut motion = vec![0.0; width];
    motion[open] = 1.0;
    pivots.iter().enumerate().for_each(|(r, &c)| motion[c] = -rows[r][open]);
    Some(motion)
}

/// 🔩️ The single changes that remove the mechanism, each proven by the same test: the support of the moving joint, a stronger existing support, a bar end without its hinge.
pub fn fixities(document: &En1993Snapshot, mechanism: &Mechanism) -> Vec<Fixity> {
    let mut trial = document.clone();
    let mut support = |index: usize| {
        let current = document.frame_nodes[index].support;
        let options: Vec<FrameNodeSupport> = [FrameNodeSupport::Roller, FrameNodeSupport::Pinned, FrameNodeSupport::Fixed]
            .into_iter()
            .filter(|&kind| {
                trial.frame_nodes[index].support = kind;
                self::mechanism(&trial).is_none()
            })
            .collect();
        trial.frame_nodes[index].support = current;
        (!options.is_empty()).then(|| Fixity::Support { node: document.frame_nodes[index].id.clone(), current, options })
    };
    let nodes = &document.frame_nodes;
    let moving = nodes.iter().position(|n| n.id == mechanism.node).and_then(&mut support);
    let existing = (0..nodes.len()).filter(|&i| nodes[i].support != FrameNodeSupport::Free && nodes[i].id != mechanism.node).find_map(&mut support);
    let mut trial = document.clone();
    let hinges = (0..document.frame_bars.len()).flat_map(|b| [(b, true), (b, false)]);
    let hinge = hinges.filter(|&(b, start)| ends(&document.frame_bars[b])[usize::from(!start)].1 == FrameBarRelease::Pinned).find_map(|(b, start)| {
        let bar = &mut trial.frame_bars[b];
        *(if start { &mut bar.release_start } else { &mut bar.release_end }) = FrameBarRelease::Rigid;
        let holds = self::mechanism(&trial).is_none();
        trial.frame_bars[b] = document.frame_bars[b].clone();
        holds.then(|| Fixity::RigidEnd { bar: document.frame_bars[b].id.clone(), at_start: start })
    });
    [moving, existing, hinge].into_iter().flatten().collect()
}
