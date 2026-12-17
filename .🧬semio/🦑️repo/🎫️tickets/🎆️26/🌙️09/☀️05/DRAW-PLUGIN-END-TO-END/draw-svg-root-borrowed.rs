/// 🔒️ Holds the root immutably throughout metadata preparation.
pub struct SvgRootPreparation<'a> { root: &'a SvgNode, probe: SvgRootProbe }

impl<'a> SvgRootPreparation<'a> {
    /// 🎟️ Starts the probe while borrowing the original root until preparation is released.
    pub fn begin(root: &'a SvgNode, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG preparation slot occupied")); }
        let extra = std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Self>();
        let needed = extra + std::mem::size_of::<Option<SvgRootProbe>>() + std::mem::size_of::<SvgRootProbe>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < needed || grant.maximum_depth == 0 || effect.remaining_work_units()? < needed as u64 { return Ok(Default::default()); }
        let mut probe = None;
        let mut progress = SvgRootProbe::begin(root, &mut probe, effect)?;
        if let Some(probe) = probe {
            if !effect.performed(extra as u64)? { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG preparation work changed")); }
            *output = Some(Self { root, probe }); progress.copied_bytes += extra;
        }
        Ok(progress)
    }
    /// ⏱️ Advances the probe against the retained immutable root.
    pub fn advance(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(SvgRootProbeTurn, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> { self.probe.advance(self.root, effect) }
    /// 📐️ Materializes viewport metadata from the retained immutable root.
    pub fn materialize_viewport(&self, output: &mut Option<SvgRootViewport>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> { self.probe.materialize_viewport(self.root, output, effect) }
    /// 🧺️ Starts a title buffer bound to the retained immutable root.
    pub fn begin_title(&self, output: &mut Option<SvgRootTitle>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> { self.probe.begin_title(self.root, output, effect) }
    /// ⏱️ Copies one title scalar while preserving the original root borrow.
    pub fn advance_title(&self, title: &mut SvgRootTitle, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> { title.advance(self.root, effect) }
}
