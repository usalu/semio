/// 🧵️ One original-source root probe turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SvgRootProbeTurn { Denied, More, Complete }

#[derive(Clone, Copy, PartialEq, Eq)]
enum SvgRootProbePhase { RootName, Attributes, Children, ChildName, TitleText, Done }

/// 🔎️ Borrows one resident SVG root while its metadata is inspected in bounded turns.
pub struct SvgRootProbe {
    identity: usize,
    phase: SvgRootProbePhase,
    name_pos: usize,
    local_start: usize,
    attr: usize,
    viewbox: Option<usize>,
    width: Option<usize>,
    height: Option<usize>,
    aspect: Option<usize>,
    child: usize,
    title_child: Option<usize>,
    title_part: usize,
    text_pos: usize,
    title_bytes: usize,
    title_first: Option<usize>,
    title_last: usize,
}

/// 📐️ Source positions and trimmed title extent found without allocating.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SvgRootProbeResult {
    pub viewbox: Option<usize>,
    pub width: Option<usize>,
    pub height: Option<usize>,
    pub aspect: Option<usize>,
    pub title_child: Option<usize>,
    pub title_start: usize,
    pub title_end: usize,
    pub default_title: bool,
}

impl SvgRootProbe {
    /// 🎟️ Starts only after the inline owner and original work are admitted.
    pub fn begin(root: &SvgNode, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if output.is_some() || !matches!(root, SvgNode::Element { .. }) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG root probe requires an element and vacant slot")); }
        let copy = std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Self>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok(Default::default()); }
        if !effect.performed(copy as u64)? { return Ok(Default::default()); }
        *output = Some(Self { identity: root as *const SvgNode as usize, phase: SvgRootProbePhase::RootName, name_pos: 0, local_start: 0, attr: 0, viewbox: None, width: None, height: None, aspect: None, child: 0, title_child: None, title_part: 0, text_pos: 0, title_bytes: 0, title_first: None, title_last: 0 });
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }

    /// ⏱️ Examines one byte, scalar, attribute, child or state transition under its original grant.
    pub fn advance(&mut self, root: &SvgNode, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(SvgRootProbeTurn, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        if self.identity != root as *const SvgNode as usize { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG root probe lost its original owner")); }
        let SvgNode::Element { name, attrs, children } = root else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG root probe lost its element")); };
        if self.phase == SvgRootProbePhase::Done { return Ok((SvgRootProbeTurn::Complete, Default::default())); }
        let copy = std::mem::size_of::<Self>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units()? < copy as u64 { return Ok((SvgRootProbeTurn::Denied, Default::default())); }
        if !effect.performed(copy as u64)? { return Ok((SvgRootProbeTurn::Denied, Default::default())); }
        match self.phase {
            SvgRootProbePhase::RootName => {
                if let Some(byte) = name.as_bytes().get(self.name_pos) {
                    self.name_pos += 1;
                    if *byte == b':' { self.local_start = self.name_pos; }
                } else {
                    if name.get(self.local_start..) != Some("svg") { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Invalid SVG document")); }
                    self.phase = SvgRootProbePhase::Attributes;
                }
            }
            SvgRootProbePhase::Attributes => {
                if let Some(attribute) = attrs.get(self.attr) {
                    match attribute.name.as_str() {
                        "viewBox" if self.viewbox.is_none() => self.viewbox = Some(self.attr),
                        "width" if self.width.is_none() => self.width = Some(self.attr),
                        "height" if self.height.is_none() => self.height = Some(self.attr),
                        "preserveAspectRatio" if self.aspect.is_none() => self.aspect = Some(self.attr),
                        _ => {}
                    }
                    self.attr += 1;
                } else { self.phase = SvgRootProbePhase::Children; }
            }
            SvgRootProbePhase::Children => {
                match children.get(self.child) {
                    None => self.phase = SvgRootProbePhase::Done,
                    Some(SvgNode::Element { .. }) => { self.name_pos = 0; self.local_start = 0; self.phase = SvgRootProbePhase::ChildName; }
                    Some(_) => self.child += 1,
                }
            }
            SvgRootProbePhase::ChildName => {
                let Some(SvgNode::Element { name, .. }) = children.get(self.child) else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title candidate changed")); };
                if let Some(byte) = name.as_bytes().get(self.name_pos) {
                    self.name_pos += 1;
                    if *byte == b':' { self.local_start = self.name_pos; }
                } else if name.get(self.local_start..) == Some("title") {
                    self.title_child = Some(self.child);
                    self.phase = SvgRootProbePhase::TitleText;
                } else {
                    self.child += 1;
                    self.phase = SvgRootProbePhase::Children;
                }
            }
            SvgRootProbePhase::TitleText => {
                let Some(SvgNode::Element { children: title, .. }) = children.get(self.child) else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title owner changed")); };
                match title.get(self.title_part) {
                    None => self.phase = SvgRootProbePhase::Done,
                    Some(SvgNode::Text { text } | SvgNode::CData { text }) => {
                        if self.text_pos == text.len() { self.title_part += 1; self.text_pos = 0; }
                        else {
                            let character = text.get(self.text_pos..).and_then(|remaining| remaining.chars().next()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "SVG title source changed"))?;
                            let end = self.title_bytes.checked_add(character.len_utf8()).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "SVG title extent overflow"))?;
                            if !character.is_whitespace() { self.title_first.get_or_insert(self.title_bytes); self.title_last = end; }
                            self.title_bytes = end;
                            self.text_pos += character.len_utf8();
                        }
                    }
                    Some(_) => { self.title_part += 1; self.text_pos = 0; }
                }
            }
            SvgRootProbePhase::Done => unreachable!(),
        }
        let result = if self.phase == SvgRootProbePhase::Done { SvgRootProbeTurn::Complete } else { SvgRootProbeTurn::More };
        Ok((result, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    /// 📐️ Returns the bounded scan result once all original ranges have been inspected.
    pub fn result(&self) -> Option<SvgRootProbeResult> {
        if self.phase != SvgRootProbePhase::Done { return None; }
        Some(SvgRootProbeResult { viewbox: self.viewbox, width: self.width, height: self.height, aspect: self.aspect, title_child: self.title_child, title_start: self.title_first.unwrap_or(0), title_end: self.title_last, default_title: self.title_first.is_none() })
    }
}
