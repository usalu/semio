use super::{B, BorrowedProjectedPackCursor, FieldProjectionSource, RetainedAllocationEffect, TextReadView, V, ValueError, ValueRefusalKind, invalid, prepare_view};

enum DiscoveryRead { Shape, Member(usize), Keyword(usize), None }

pub(super) enum PreparedDiscovery<'a> {
    Shape(V<'a>),
    MemberPresent(bool),
    Keyword(TextReadView<'a>),
    None,
}

impl BorrowedProjectedPackCursor {
    fn next_discovery_read(&self) -> DiscoveryRead {
        let frame = self.frames[self.depth];
        match frame.phase {
            0 => DiscoveryRead::Shape,
            30 if frame.index < frame.length => DiscoveryRead::Member(frame.index),
            31 if matches!(frame.shape, Some(B::Statements(_))) => DiscoveryRead::Keyword(frame.index),
            _ => DiscoveryRead::None,
        }
    }

    fn discover_member_path(&self, index: usize) -> Result<[usize; 64], ValueError> {
        if self.depth >= self.path.len() {
            return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "Pack discovery exceeds caller logical source depth"));
        }
        let mut path = self.path;
        path[self.depth] = index;
        Ok(path)
    }

    /// 🔎️ Quotes the next borrowed discovery projection without visiting the original.
    pub(super) fn discover_work_demand(&self, source: &dyn FieldProjectionSource) -> Result<u64, ValueError> {
        match self.next_discovery_read() {
            DiscoveryRead::Shape => source.projection_work_demand(&self.path[..self.depth]),
            DiscoveryRead::Member(index) => {
                let path = self.discover_member_path(index)?;
                source.projection_work_demand(&path[..=self.depth])
            }
            DiscoveryRead::Keyword(index) => source.projection_key_work_demand(&self.path[..self.depth], index),
            DiscoveryRead::None => Ok(0),
        }
    }

    /// 🎟️ Prepares the single source read, if any, before changing the discovery cursor.
    pub(super) fn prepare_discovery<'a>(
        &self,
        source: &'a dyn FieldProjectionSource,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<PreparedDiscovery<'a>>, ValueError> {
        match self.next_discovery_read() {
            DiscoveryRead::Shape => Ok(prepare_view(source, &self.path[..self.depth], effect)?.map(PreparedDiscovery::Shape)),
            DiscoveryRead::Member(index) => {
                let path = self.discover_member_path(index)?;
                Ok(prepare_view(source, &path[..=self.depth], effect)?
                    .map(|view| PreparedDiscovery::MemberPresent(!matches!(view, V::Absent))))
            }
            DiscoveryRead::Keyword(index) => {
                let path = &self.path[..self.depth];
                let quote = source.projection_key_work_demand(path, index)?;
                let before = effect.performed_work();
                let key = source.projection_key_view_funded(path, index, effect)?;
                let spent = effect.performed_work() - before;
                if spent > u128::from(quote) || key.is_none() && spent != 0 {
                    return Err(invalid("Pack discovery key exceeded its Work quote"));
                }
                Ok(key.map(PreparedDiscovery::Keyword))
            }
            DiscoveryRead::None => Ok(Some(PreparedDiscovery::None)),
        }
    }
}

pub(super) enum PreparedExpression<'a> {
    Field(V<'a>),
    Comparison(TextReadView<'a>),
    Candidate(Option<usize>),
}

impl BorrowedProjectedPackCursor {
    fn expression_candidate(&self) -> Result<Option<super::Symbol>, ValueError> {
        let index = self.expression_state.index;
        if index == self.symbols.len() {
            return Ok(None);
        }
        let slot = self.order.get(index).ok_or_else(|| invalid("Pack expression lost its symbol order"))?;
        self.symbols.get(*slot as usize).copied().map(Some)
            .ok_or_else(|| invalid("Pack expression lost its retained symbol"))
    }

    /// 🎫️ Quotes only the source used by the next expression action.
    pub(super) fn expression_source_work_demand(&self, source: &dyn FieldProjectionSource) -> Result<u64, ValueError> {
        if self.expression_state.pending_comparison.is_some() {
            return self.expression_candidate()?
                .ok_or_else(|| invalid("Pack expression comparison lost its symbol"))?
                .text_work_demand(source);
        }
        if self.expression_state.mode == 1 {
            return self.expression_candidate()?.filter(|symbol| symbol.selected)
                .map_or(Ok(0), |symbol| symbol.text_work_demand(source));
        }
        source.projection_work_demand(&self.path[..self.depth])
    }

    /// 🧮️ Prepares one expression field or symbol before mutating its cursor.
    pub(super) fn prepare_expression<'a>(
        &self,
        source: &'a dyn FieldProjectionSource,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<PreparedExpression<'a>>, ValueError> {
        if self.expression_state.pending_comparison.is_some() {
            let symbol = self.expression_candidate()?.ok_or_else(|| invalid("Pack expression comparison lost its symbol"))?;
            return Ok(symbol.prepare_text(source, effect)?.map(PreparedExpression::Comparison));
        }
        if self.expression_state.mode == 1 {
            return match self.expression_candidate()?.filter(|symbol| symbol.selected) {
                Some(symbol) => Ok(symbol.prepare_text(source, effect)?
                    .map(|text| PreparedExpression::Candidate(Some(text.len())))),
                None => Ok(Some(PreparedExpression::Candidate(None))),
            };
        }
        Ok(prepare_view(source, &self.path[..self.depth], effect)?.map(PreparedExpression::Field))
    }
}
