/// 📐️ A funded SVG viewport and its user-space extent.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SvgRootViewport { pub width: f64, pub height: f64, pub transform: [f64; 6], pub user_viewport: [f64; 2] }

/// 🧺️ Owns a bounded title buffer while it is copied from the original root.
#[derive(semio_framework_value::RetireOwned)]
pub struct SvgRootTitle {
    identity: usize,
    title_child: Option<usize>,
    title_start: usize,
    title_end: usize,
    part: usize,
    text_pos: usize,
    logical_pos: usize,
    default_pos: usize,
    default_title: bool,
    done: bool,
    text: String,
}

fn root_selected<'a>(attrs: &'a [SvgAttr], index: Option<usize>, expected: &str) -> Result<Option<&'a SvgAttributeValue>, semio_framework_value::ValueError> {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    match index {
        None => Ok(None),
        Some(index) => attrs.get(index).filter(|attr| attr.name == expected).map(|attr| Some(&attr.value)).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG root attribute owner changed")),
    }
}

fn root_length(value: Option<&SvgAttributeValue>, fallback: f64) -> Result<f64, semio_framework_value::ValueError> {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "Invalid SVG dimension");
    let result = match value {
        None => fallback,
        Some(SvgAttributeValue::Length(value)) => {
            let factor = match value.unit.as_str() { "" | "px" => 1.0, "pt" => 96.0 / 72.0, "pc" => 16.0, "mm" => 96.0 / 25.4, "cm" => 96.0 / 2.54, "in" => 96.0, _ => return Err(invalid()) };
            value.magnitude * factor
        }
        Some(SvgAttributeValue::Text(value)) => {
            let value = value.trim();
            let mut selected = (value, 1.0);
            for (unit, factor) in [("px",1.0),("pt",96.0/72.0),("pc",16.0),("mm",96.0/25.4),("cm",96.0/2.54),("in",96.0)] {
                if let Some(number) = value.strip_suffix(unit) { selected = (number, factor); break; }
            }
            selected.0.trim().parse::<f64>().map_err(|_| invalid())? * selected.1
        }
        _ => return Err(invalid()),
    };
    if result.is_finite() && result >= 0.0 { Ok(result) } else { Err(invalid()) }
}

impl SvgRootProbe {
    fn original_attrs<'a>(&self, root: &'a SvgNode) -> Result<&'a [SvgAttr], semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if self.phase != SvgRootProbePhase::Done || self.identity != root as *const SvgNode as usize { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG root probe is incomplete or changed")); }
        let SvgNode::Element { attrs, .. } = root else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG root owner changed")); };
        Ok(attrs)
    }

    /// 📐️ Quotes bounded metadata work for the selected original viewport attributes.
    pub fn viewport_demand(&self, root: &SvgNode) -> Result<(semio_framework_value::RetirementDemand, u64), semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let attrs = self.original_attrs(root)?;
        let viewbox = root_selected(attrs, self.viewbox, "viewBox")?;
        let width = root_selected(attrs, self.width, "width")?;
        let height = root_selected(attrs, self.height, "height")?;
        let aspect = root_selected(attrs, self.aspect, "preserveAspectRatio")?;
        let mut bytes = 0usize;
        for value in [width, height, if matches!(viewbox, Some(SvgAttributeValue::ViewBox(_))) { aspect } else { None }] {
            if let Some(SvgAttributeValue::Text(text)) = value { bytes = bytes.checked_add(text.len()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "SVG viewport extent overflow"))?; }
        }
        if bytes > 32768 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "SVG viewport text exceeds one page")); }
        let work = (bytes as u64).checked_mul(4).and_then(|n| n.checked_add(1)).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "SVG viewport work overflow"))?;
        Ok((semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<SvgRootViewport>>() + std::mem::size_of::<SvgRootViewport>(), depth: 1, ..Default::default() }, work))
    }

    /// 🎟️ Computes one bounded viewport into a vacant original-owned slot.
    pub fn materialize_viewport(&self, root: &SvgNode, output: &mut Option<SvgRootViewport>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG viewport slot occupied")); }
        let (demand, work) = self.viewport_demand(root)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work { return Ok(Default::default()); }
        if !effect.performed(work)? { return Ok(Default::default()); }
        let attrs = self.original_attrs(root)?;
        let viewbox = root_selected(attrs, self.viewbox, "viewBox")?;
        let bounds = match viewbox {
            None => None,
            Some(SvgAttributeValue::ViewBox(value)) => Some([value.min_x, value.min_y, value.width, value.height]),
            _ => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "SVG viewport requires decoded view box")),
        };
        if bounds.as_ref().is_some_and(|value| value[2] <= 0.0 || value[3] <= 0.0) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "SVG viewBox needs positive width and height")); }
        let width = root_length(root_selected(attrs, self.width, "width")?, bounds.as_ref().map_or(300.0, |v| v[2]))?;
        let height = root_length(root_selected(attrs, self.height, "height")?, bounds.as_ref().map_or(150.0, |v| v[3]))?;
        let user_viewport = bounds.as_ref().map_or([width, height], |v| [v[2], v[3]]);
        let transform = if let Some(bounds) = bounds {
            let text = match root_selected(attrs, self.aspect, "preserveAspectRatio")? { Some(SvgAttributeValue::Text(text)) => text.as_str(), _ => "xMidYMid meet" };
            let mut parts = text.split_ascii_whitespace();
            let align = parts.next().unwrap_or("xMidYMid");
            let mode = parts.next().unwrap_or("meet");
            if parts.next().is_some() || !["meet", "slice"].contains(&mode) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Invalid SVG aspect ratio")); }
            let (mut sx, mut sy, mut dx, mut dy) = (width / bounds[2], height / bounds[3], 0.0, 0.0);
            if align != "none" {
                let valid = ["xMinYMin", "xMidYMin", "xMaxYMin", "xMinYMid", "xMidYMid", "xMaxYMid", "xMinYMax", "xMidYMax", "xMaxYMax"];
                if !valid.contains(&align) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Invalid SVG aspect ratio")); }
                sx = if mode == "slice" { sx.max(sy) } else { sx.min(sy) }; sy = sx;
                let part = |value| match value { "Min" => 0.0, "Mid" => 0.5, _ => 1.0 };
                dx = (width - bounds[2] * sx) * part(&align[1..4]); dy = (height - bounds[3] * sy) * part(&align[5..]);
            }
            [sx, 0.0, 0.0, sy, dx - bounds[0] * sx, dy - bounds[1] * sy]
        } else { [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] };
        *output = Some(SvgRootViewport { width, height, transform, user_viewport });
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    /// 🎟️ Creates the original title buffer after its bounded allocation is admitted.
    pub fn begin_title(&self, root: &SvgNode, output: &mut Option<SvgRootTitle>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        self.original_attrs(root)?;
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title slot occupied")); }
        let default_title = self.title_first.is_none();
        let start = self.title_first.unwrap_or(0);
        let capacity = if default_title { 3 } else { self.title_last - start };
        if capacity > 32768 { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "SVG title exceeds one page")); }
        let copy = std::mem::size_of::<Option<SvgRootTitle>>() + std::mem::size_of::<SvgRootTitle>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < capacity || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title allocation marker occupied")); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *output = Some(SvgRootTitle { identity: self.identity, title_child: self.title_child, title_start: start, title_end: self.title_last, part: 0, text_pos: 0, logical_pos: 0, default_pos: 0, default_title, done: false, text: String::new() });
        *effect.actual() = Some(0);
        let text = &mut output.as_mut().expect("SVG title owner remains resident").text;
        if text.try_reserve_exact(capacity).is_err() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "SVG title allocation failed").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })); }
        let actual = text.capacity();
        *effect.actual() = Some(actual);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, ..Default::default() };
        if actual > grant.maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title capacity exceeded grant").with_retained_progress(receipt)); }
        Ok(receipt)
    }
}

impl SvgRootTitle {
    /// ⏱️ Copies at most one original title scalar under its copy and work grant.
    pub fn advance(&mut self, root: &SvgNode, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(bool, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if self.identity != root as *const SvgNode as usize { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title root changed")); }
        if self.done { return Ok((true, Default::default())); }
        let copy = std::mem::size_of::<Self>() + 4;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok((false, Default::default())); }
        if !effect.performed(copy as u64)? { return Ok((false, Default::default())); }
        if self.default_title {
            let byte = b"SVG"[self.default_pos];
            self.text.push(byte as char); self.default_pos += 1; self.done = self.default_pos == 3;
        } else {
            let SvgNode::Element { children, .. } = root else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title root changed")); };
            let Some(SvgNode::Element { children: title, .. }) = self.title_child.and_then(|index| children.get(index)) else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title owner changed")); };
            if self.logical_pos >= self.title_end { self.done = true; }
            else {
                match title.get(self.part) {
                    None => return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title source ended early")),
                    Some(SvgNode::Text { text } | SvgNode::CData { text }) => {
                        if self.text_pos == text.len() { self.part += 1; self.text_pos = 0; }
                        else {
                            let character = text.get(self.text_pos..).and_then(|remaining| remaining.chars().next()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title source changed"))?;
                            let end = self.logical_pos.checked_add(character.len_utf8()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "SVG title extent overflow"))?;
                            if self.logical_pos >= self.title_start && end <= self.title_end {
                                if self.text.capacity().saturating_sub(self.text.len()) < character.len_utf8() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title backing changed")); }
                                self.text.push(character);
                            }
                            self.logical_pos = end; self.text_pos += character.len_utf8();
                            if self.logical_pos >= self.title_end { self.done = true; }
                        }
                    }
                    Some(_) => { self.part += 1; self.text_pos = 0; }
                }
            }
        }
        Ok((self.done, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    /// 📦️ Moves a completed title into a vacant caller-owned slot under its transfer grant.
    pub fn take(owner: &mut Option<Self>, output: &mut Option<String>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if output.is_some() || !owner.as_ref().is_some_and(|owner| owner.done) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title transfer is not ready")); }
        let copy = std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Option<String>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        let Self { text, .. } = owner.take().expect("checked SVG title remains resident");
        *output = Some(text);
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }
}

impl SvgRootTitle {
    /// 🧹️ Transfers a cancelled title buffer into bounded controlled retirement.
    pub fn begin_retirement(owner: &mut Option<Self>, output: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<Self>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        if owner.is_none() || output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title retirement slots invalid")); }
        let copy = std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Self>() + std::mem::size_of::<Option<ControlledRetirement<Self>>>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *output = Some(ControlledRetirement::retain(owner.take().expect("checked title owner")));
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }
}
