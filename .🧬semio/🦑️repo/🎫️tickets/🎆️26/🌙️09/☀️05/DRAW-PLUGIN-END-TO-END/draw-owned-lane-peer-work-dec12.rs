    pub fn step(&mut self, source: SceneIdentity, build: u64, units: usize, grant: RetainedCloneGrant) -> RetainedWorkOutcome {
        if !self.valid(source, build) {
            return RetainedWorkOutcome { result: Err(fault()), work: 0 };
        }
        if self.ready() {
            return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 };
        }
        let pending = || RetainedWorkOutcome {
            result: Ok(RetainedCloneStep::Progress(Default::default())),
            work: 0,
        };
        let bytes = self.lane.retained_bytes();
        let depth = match bytes.next_get_depth_demand(self.at) {
            Ok(depth) => depth,
            Err(error) => return RetainedWorkOutcome { result: Err(error.into()), work: 0 },
        };
        let lookup = match bytes.get_source_work_demand(self.at) {
            Ok(work) => work,
            Err(error) => return RetainedWorkOutcome { result: Err(error.into()), work: 0 },
        };
        let lookup = usize::try_from(lookup).unwrap_or(usize::MAX).saturating_add(2);
        let count = units.saturating_sub(lookup.saturating_add(1)).min(QUANTUM);
        let might_end = self.at.saturating_add(count) >= self.end;
        let base = std::mem::size_of::<usize>() + 2 * std::mem::size_of::<u64>();
        let boundary = 2 * std::mem::size_of::<usize>() + std::mem::size_of::<LaneSegment>();
        if count == 0 || grant.maximum_items == 0 || grant.maximum_depth < depth.max(1)
            || grant.maximum_copy_bytes < base + if might_end { boundary } else { 0 }
        {
            return pending();
        }
        let Some(page) = bytes.contiguous_at(self.at) else {
            return RetainedWorkOutcome { result: Err(fault()), work: lookup as u128 };
        };
        let mut work = lookup as u128;
        let mut ended = false;
        for &byte in page.iter().take(count) {
            work += 1;
            if self.at >= self.end && byte & 0xC0 != 0x80 {
                ended = true;
                break;
            }
            self.whole = (self.whole ^ u64::from(byte)).wrapping_mul(PRIME);
            self.part = (self.part ^ u64::from(byte)).wrapping_mul(PRIME);
            self.at += 1;
        }
        ended |= self.at == self.lane.len();
        if ended {
            work += 1;
            self.segments.push(LaneSegment { start: self.start, end: self.at, digest: self.part });
            self.start = self.at;
            self.end = segment_target(self.lane.len(), self.start);
            self.part = OFFSET;
        }
        let progress = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: base + if ended { boundary } else { 0 },
            ..Default::default()
        };
        RetainedWorkOutcome {
            result: Ok(if self.ready() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }),
            work,
        }
    }
