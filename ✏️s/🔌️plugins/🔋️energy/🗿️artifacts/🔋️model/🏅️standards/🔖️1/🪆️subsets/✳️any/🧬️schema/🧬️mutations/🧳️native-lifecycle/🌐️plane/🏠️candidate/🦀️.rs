//! 🏠️ Prepares a candidate surface plane without publishing a partial geometry change.
use super::*;

/// 📐️ A funded host scan produces one reusable plane for every hosted aperture.
pub struct CandidateHostPlane<S: OriginalFenestrationPlane> {
    host: Bound,
    body: Option<usize>,
    offset: usize,
    sum: [f64; 3],
    normal: [f64; 3],
    result: Option<Result<([f64; 3], [f64; 3]), RowOutcome>>,
    phase: u8,
    closing: bool,
    flight: Flight,
    marker: std::marker::PhantomData<S>,
}

impl<S: OriginalFenestrationPlane> CandidateHostPlane<S> {
    /// 🌱️ Starts an unbound candidate plane scan.
    pub fn new() -> Self {
        Self { host: Default::default(), body: None, offset: 0, sum: [0.0; 3], normal: [0.0; 3], result: None, phase: 0, closing: false, flight: Default::default(), marker: Default::default() }
    }

    /// 📏️ Quotes the next binding, edge or normalization step.
    pub fn quote(&self, host: RetainedCloneRef<'_, Vec<[f64; 3]>>, body: usize) -> Result<Quote, ValueError> {
        if self.closing || self.result.is_some() || self.body.is_some_and(|value| value != body) || !self.flight.idle() { return Err(invalid()); }
        host.check_binding(&self.host.0)?;
        match self.phase {
            0 => Ok((nested(scalar(host.binding_copy_bytes() + size_of::<usize>()), 1)?, host.binding_work_demand(&self.host.0)?)),
            1..=4 => Ok((scalar(8 * size_of::<[f64; 3]>() + 4 * size_of::<usize>() + 2), 1)),
            _ => Err(invalid()),
        }
    }

    fn inspect_edge(&mut self, points: &[[f64; 3]]) {
        if self.offset == points.len() { self.phase = 3; }
        else {
            let point = points[self.offset];
            if !point.iter().all(|coordinate| coordinate.is_finite()) { self.result = Some(Err(RowOutcome::Invalid)); }
            else { S::accumulate(&mut self.sum, point, points[(self.offset + 1) % points.len()]); self.offset += 1; }
        }
    }

    fn normalize(&mut self) {
        let normal = S::normal(self.sum);
        if !normal.iter().all(|coordinate| coordinate.is_finite()) || normal.iter().map(|coordinate| coordinate.abs()).sum::<f64>() < 1e-12 {
            self.result = Some(Err(RowOutcome::Invalid));
        } else { self.normal = normal; self.offset = 0; self.phase = 4; }
    }

    fn inspect_planarity(&mut self, points: &[[f64; 3]]) {
        if self.offset == points.len() { self.result = Some(Ok((points[0], self.normal))); }
        else if !point_on_plane(points[self.offset], points[0], self.normal, S::TOLERANCE) { self.result = Some(Err(RowOutcome::Invalid)); }
        else { self.offset += 1; }
    }

    /// 🪡️ Inspects at most one edge in a funded turn.
    pub fn advance_reply<'r>(&mut self, host: RetainedCloneRef<'_, Vec<[f64; 3]>>, body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let quote = if recover { None } else { Some(self.quote(host, body)) };
        let grant = effect.grant();
        custody::gated(effect, reply, quote, max, |effect, work| {
            let mut progress = receipt(scalar(1));
            self.body = Some(body);
            match self.phase {
                0 => { progress = add(bind(host, &mut self.host, &mut effect.nested(child(grant, 1 + size_of::<usize>())), work)?, 1 + size_of::<usize>())?; self.phase = 1; }
                1 => { if host.get().len() < 3 { self.result = Some(Err(RowOutcome::Invalid)); } else { self.phase = 2; } }
                2 => self.inspect_edge(host.get()),
                3 => self.normalize(),
                4 => self.inspect_planarity(host.get()),
                _ => return Err(invalid().into()),
            }
            Ok(if self.result.is_some() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })
    }

    /// 📍️ Returns the anchor and normalized normal after every edge is checked.
    pub fn result(&self) -> Option<Result<([f64; 3], [f64; 3]), RowOutcome>> { self.result }

    /// 🧹️ Starts controlled retirement of the input binding.
    pub fn begin_close(&mut self) { self.closing = true; self.mark_close(); }
    custody_impl!(host);
}

semio_s_artifact_energy_model_native_mutations::std_cursor!([S: OriginalFenestrationPlane] CandidateHostPlane<S>, [], |owner| owner.begin_close());

#[cfg(test)]
mod tests {
    use super::*;

    struct Plane;
    impl OriginalFenestrationPlane for Plane {
        const TOLERANCE: f64 = 1e-9;
        fn accumulate(sum: &mut [f64; 3], a: [f64; 3], b: [f64; 3]) {
            sum[0] += (a[1] - b[1]) * (a[2] + b[2]);
            sum[1] += (a[2] - b[2]) * (a[0] + b[0]);
            sum[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        fn normal(sum: [f64; 3]) -> [f64; 3] {
            let length = sum.iter().map(|value| value * value).sum::<f64>().sqrt();
            if length == 0.0 { return [0.0; 3]; }
            sum.map(|value| value / length)
        }
    }

    #[test]
    fn scans_each_edge_before_yielding_a_candidate_plane() {
        let points = [[0.0, 2.0, 0.0], [4.0, 2.0, 0.0], [4.0, 2.0, 3.0], [0.0, 2.0, 3.0]];
        let mut scan = CandidateHostPlane::<Plane>::new();
        for expected in 1..=points.len() {
            scan.inspect_edge(&points);
            assert_eq!(scan.offset, expected);
            assert!(scan.result().is_none());
        }
        scan.inspect_edge(&points);
        scan.normalize();
        for _ in 0..=points.len() { scan.inspect_planarity(&points); }
        let (anchor, normal) = scan.result().unwrap().unwrap();
        assert_eq!(anchor, points[0]);
        assert!(super::super::point_on_plane([1.0, 2.0, 1.0], anchor, normal, Plane::TOLERANCE));
        assert!(!super::super::point_on_plane([1.0, 0.0, 1.0], anchor, normal, Plane::TOLERANCE));
    }

    #[test]
    fn refuses_nonfinite_or_zero_area_input() {
        let bad = [[0.0, 0.0, 0.0], [f64::NAN, 1.0, 0.0], [1.0, 0.0, 0.0]];
        let mut scan = CandidateHostPlane::<Plane>::new();
        scan.inspect_edge(&bad);
        scan.inspect_edge(&bad);
        assert_eq!(scan.result(), Some(Err(RowOutcome::Invalid)));
        let flat = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        let mut scan = CandidateHostPlane::<Plane>::new();
        for _ in 0..flat.len() { scan.inspect_edge(&flat); }
        scan.normalize();
        assert_eq!(scan.result(), Some(Err(RowOutcome::Invalid)));
        let warped = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.2, 1.0]];
        let mut scan = CandidateHostPlane::<Plane>::new();
        for _ in 0..warped.len() { scan.inspect_edge(&warped); }
        scan.normalize();
        for _ in 0..warped.len() {
            if scan.result().is_some() { break; }
            scan.inspect_planarity(&warped);
        }
        assert_eq!(scan.result(), Some(Err(RowOutcome::Invalid)));
    }
}
