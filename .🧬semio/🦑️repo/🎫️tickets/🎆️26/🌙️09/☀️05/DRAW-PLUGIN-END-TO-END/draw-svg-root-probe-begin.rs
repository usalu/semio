    /// 🔎️ Begins funded metadata inspection while the original root remains in its caller-owned slot.
    pub fn begin_root_probe(root: &Option<SvgNode>, id: &str, probe: &mut Option<SvgRootProbe>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if id.is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "SVG import needs a document id")); }
        let root = root.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "SVG import root absent"))?;
        SvgRootProbe::begin(root, probe, effect)
    }

