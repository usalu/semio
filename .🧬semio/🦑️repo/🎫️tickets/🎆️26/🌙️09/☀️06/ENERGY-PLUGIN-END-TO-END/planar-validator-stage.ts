import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),base="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/",owner=base+"🦀️.rs",test=base+"🧪️tests/🔬️unit/🦀️.rs";
const source=readFileSync(owner,"utf8"),tests=readFileSync(test,"utf8"),marker="// #endregion 🔖️Validation";
if(source.split(marker).length!==2)throw Error("geometry preimage drift");
const implementation=String.raw`
/// 🚦️ One terminal or resumable result of a bounded planar-ring validation turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RingValidation {
    Pending { completed: u64 },
    Valid { area_m2: f64, completed: u64 },
    Invalid { reason: RingInvalid, completed: u64 },
    Cancelled { completed: u64 },
}

/// ⛔️ Why the validator cannot admit an authored ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingInvalid { Tolerance, TooFew, NonFinite, Degenerate, NonPlanar, Crossing, Ambiguous }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RingPhase { Sum, Plane, Pairs }

/// 🧭️ Borrows one immutable ring; every step visits at most one vertex or one edge pair.
pub struct PlanarRingValidation<'a> {
    vertices: &'a [[f64; 3]], tolerance_m: f64, phase: RingPhase, cursor: usize,
    first: usize, second: usize, sum: [f64; 3], normal_length: f64, axis: usize,
    area_m2: f64, completed: u64, terminal: Option<RingValidation>,
}

impl<'a> PlanarRingValidation<'a> {
    /// 🌱️ Binds validation to an immutable ring and an explicit caller-owned plane tolerance.
    pub fn new(vertices: &'a [[f64; 3]], tolerance_m: f64) -> Self {
        let terminal = if !tolerance_m.is_finite() || tolerance_m < 0.0 { Some(RingValidation::Invalid { reason: RingInvalid::Tolerance, completed: 0 }) }
            else if vertices.len() < 3 { Some(RingValidation::Invalid { reason: RingInvalid::TooFew, completed: 0 }) } else { None };
        Self { vertices, tolerance_m, phase: RingPhase::Sum, cursor: 0, first: 0, second: 1, sum: [0.0; 3], normal_length: 0.0, axis: 0, area_m2: 0.0, completed: 0, terminal }
    }

    /// 🛑️ Cancels without consuming or changing the borrowed source.
    pub fn cancel(&mut self) -> RingValidation {
        if self.terminal.is_none() { self.terminal = Some(RingValidation::Cancelled { completed: self.completed }); }
        self.terminal.unwrap()
    }

    fn invalid(&mut self, reason: RingInvalid) -> RingValidation {
        let result = RingValidation::Invalid { reason, completed: self.completed };
        self.terminal = Some(result);
        result
    }

    fn project(&self, index: usize) -> [f64; 2] {
        let p = self.vertices[index]; let o = self.vertices[0];
        match self.axis { 0 => [p[1] - o[1], p[2] - o[2]], 1 => [p[0] - o[0], p[2] - o[2]], _ => [p[0] - o[0], p[1] - o[1]] }
    }

    /// ➡️ Advances one bounded turn and returns monotone completed-work progress.
    pub fn step(&mut self) -> RingValidation {
        if let Some(result) = self.terminal { return result; }
        self.completed = self.completed.saturating_add(1);
        let n = self.vertices.len();
        match self.phase {
            RingPhase::Sum => {
                let a = self.vertices[self.cursor]; let b = self.vertices[(self.cursor + 1) % n]; let o = self.vertices[0];
                if !a.iter().chain(b.iter()).all(|v| v.is_finite()) { return self.invalid(RingInvalid::NonFinite); }
                if a == b { return self.invalid(RingInvalid::Degenerate); }
                let a = [a[0]-o[0], a[1]-o[1], a[2]-o[2]]; let b = [b[0]-o[0], b[1]-o[1], b[2]-o[2]];
                self.sum[0] += a[1]*b[2]-a[2]*b[1]; self.sum[1] += a[2]*b[0]-a[0]*b[2]; self.sum[2] += a[0]*b[1]-a[1]*b[0];
                if !self.sum.iter().all(|v| v.is_finite()) { return self.invalid(RingInvalid::NonFinite); }
                self.cursor += 1;
                if self.cursor == n {
                    self.normal_length = self.sum[0].hypot(self.sum[1]).hypot(self.sum[2]);
                    if !self.normal_length.is_finite() { return self.invalid(RingInvalid::NonFinite); }
                    if self.normal_length == 0.0 { return self.invalid(RingInvalid::Degenerate); }
                    self.area_m2 = self.normal_length * 0.5;
                    if self.area_m2 == 0.0 { return self.invalid(RingInvalid::Ambiguous); }
                    self.axis = if self.sum[0].abs() >= self.sum[1].abs() && self.sum[0].abs() >= self.sum[2].abs() { 0 } else if self.sum[1].abs() >= self.sum[2].abs() { 1 } else { 2 };
                    self.cursor = 0; self.phase = RingPhase::Plane;
                }
            }
            RingPhase::Plane => {
                let p = self.vertices[self.cursor]; let o = self.vertices[0];
                let distance = ((p[0]-o[0])*(self.sum[0]/self.normal_length) + (p[1]-o[1])*(self.sum[1]/self.normal_length) + (p[2]-o[2])*(self.sum[2]/self.normal_length)).abs();
                if !distance.is_finite() { return self.invalid(RingInvalid::NonFinite); }
                if distance > self.tolerance_m { return self.invalid(RingInvalid::NonPlanar); }
                self.cursor += 1;
                if self.cursor == n { self.phase = RingPhase::Pairs; }
            }
            RingPhase::Pairs => {
                let i = self.first; let j = self.second;
                let a = self.project(i); let b = self.project((i+1)%n); let c = self.project(j); let d = self.project((j+1)%n);
                if !a.iter().chain(b.iter()).chain(c.iter()).chain(d.iter()).all(|v| v.is_finite()) { return self.invalid(RingInvalid::NonFinite); }
                let adjacent = j == i+1 || (i == 0 && j == n-1);
                if adjacent {
                    let (p, q, r) = if j == i+1 { (a,b,d) } else { (c,d,b) };
                    if ring_side(p,q,r).is_none() {
                        let x = (p[0]-q[0])*(r[0]-q[0]); let y = (p[1]-q[1])*(r[1]-q[1]);
                        let dot = x+y; let magnitude = x.abs()+y.abs();
                        if !dot.is_finite() || !magnitude.is_finite() { return self.invalid(RingInvalid::NonFinite); }
                        if magnitude < f64::MIN_POSITIVE || dot >= -4.0*f64::EPSILON*magnitude { return self.invalid(RingInvalid::Ambiguous); }
                    }
                } else if a[0].min(b[0]) <= c[0].max(d[0]) && c[0].min(d[0]) <= a[0].max(b[0]) && a[1].min(b[1]) <= c[1].max(d[1]) && c[1].min(d[1]) <= a[1].max(b[1]) {
                    let sides = [ring_side(a,b,c), ring_side(a,b,d), ring_side(c,d,a), ring_side(c,d,b)];
                    if sides.iter().any(Option::is_none) { return self.invalid(RingInvalid::Ambiguous); }
                    if sides[0] != sides[1] && sides[2] != sides[3] { return self.invalid(RingInvalid::Crossing); }
                }
                self.second += 1;
                if self.second == n { self.first += 1; self.second = self.first + 1; }
                if self.first + 1 == n {
                    let result = RingValidation::Valid { area_m2: self.area_m2, completed: self.completed }; self.terminal = Some(result); return result;
                }
            }
        }
        RingValidation::Pending { completed: self.completed }
    }
}

fn ring_side(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<bool> {
    let left = (a[0]-c[0])*(b[1]-c[1]); let right = (a[1]-c[1])*(b[0]-c[0]);
    let determinant = left-right; let magnitude = left.abs()+right.abs();
    if !determinant.is_finite() || !magnitude.is_finite() || (magnitude != 0.0 && magnitude < f64::MIN_POSITIVE) || determinant.abs() <= (3.0 + 16.0*f64::EPSILON)*f64::EPSILON*magnitude { None } else { Some(determinant > 0.0) }
}

`;
const extra=String.raw`

#[test]
fn planar_ring_validation_is_resumable_and_rejects_bad_rings() {
    fn finish(vertices: &[[f64;3]]) -> RingValidation {
        let mut work = PlanarRingValidation::new(vertices, 1e-8); let mut last = 0;
        loop { match work.step() { RingValidation::Pending { completed } => { assert!(completed > last); last = completed; }, result => return result } }
    }
    let ring = [[0.0,0.0,0.0],[4.0,0.0,0.0],[4.0,4.0,0.0],[2.0,1.0,0.0],[0.0,4.0,0.0]];
    for offset in 0..ring.len() {
        let shifted: Vec<_> = (0..ring.len()).map(|i| ring[(i+offset)%ring.len()]).collect();
        let reversed: Vec<_> = shifted.iter().copied().rev().collect();
        let rotated: Vec<_> = shifted.iter().map(|p| [1e9+p[0],-2e9,3e9+p[1]]).collect();
        for points in [&shifted,&reversed,&rotated] { assert!(matches!(finish(points), RingValidation::Valid { area_m2, .. } if (area_m2-10.0).abs()<1e-12)); }
    }
    let crossing = [[0.0,0.0,0.0],[4.0,4.0,0.0],[0.0,3.0,0.0],[3.0,0.0,0.0]];
    assert!(matches!(finish(&crossing), RingValidation::Invalid { reason: RingInvalid::Crossing, .. }));
    let warped = [[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,1.0],[0.0,1.0,0.0]];
    assert!(matches!(finish(&warped), RingValidation::Invalid { reason: RingInvalid::NonPlanar, .. }));
    let duplicate = [[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]];
    assert!(matches!(finish(&duplicate), RingValidation::Invalid { reason: RingInvalid::Degenerate, .. }));
    let overlap = [[0.0,0.0,0.0],[4.0,0.0,0.0],[1.0,0.0,0.0],[1.0,2.0,0.0],[0.0,2.0,0.0]];
    assert!(matches!(finish(&overlap), RingValidation::Invalid { reason: RingInvalid::Ambiguous, .. }));
    let collinear = [[0.0,0.0,0.0],[2.0,0.0,0.0],[4.0,0.0,0.0],[4.0,4.0,0.0],[0.0,4.0,0.0]];
    assert!(matches!(finish(&collinear), RingValidation::Valid { area_m2, .. } if (area_m2-16.0).abs()<1e-12));
    let nonfinite = [[0.0,0.0,0.0],[f64::NAN,0.0,0.0],[0.0,1.0,0.0]];
    assert!(matches!(finish(&nonfinite), RingValidation::Invalid { reason: RingInvalid::NonFinite, .. }));
    assert!(matches!(PlanarRingValidation::new(&ring, -1.0).step(), RingValidation::Invalid { reason: RingInvalid::Tolerance, .. }));
    let mut cancelled = PlanarRingValidation::new(&ring, 1e-8);
    assert!(matches!(cancelled.step(), RingValidation::Pending { completed: 1 }));
    assert_eq!(cancelled.cancel(), RingValidation::Cancelled { completed: 1 });
    assert_eq!(cancelled.step(), RingValidation::Cancelled { completed: 1 });
}
`;
const updated=source.replace(marker,implementation+marker),updatedTests=tests+extra,sha=(s:string)=>createHash("sha256").update(s).digest("hex"),rows:any[]=[],diffs:string[]=[];
for(const [path,old,next] of [[owner,source,updated],[test,tests,updatedTests]]){rows.push({path,pre:sha(old),post:sha(next)});diffs.push(createTwoFilesPatch(`a/${path}`,`b/${path}`,old,next,"","").replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n"));}
const stage=resolve(import.meta.dir,"🗑️generated/planar-validator"),patch=diffs.join("");mkdirSync(stage,{recursive:true});writeFileSync(resolve(stage,"changes.patch"),patch);writeFileSync(resolve(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"planar",patch:"changes.patch",patchSha256:sha(patch),files:rows,inputs:[]},null,2)+"\n");
const admitted=readPatchStageV1(root,stage,readLandPolicyV1());admitted.verify();console.log(JSON.stringify({stage,patchSha256:sha(patch),files:rows.length,ready:false}));
