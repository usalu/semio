    /// 📏️ Quotes the prefix of a borrowed slice that fits this already admitted leaf.
    pub fn next_bulk_append_demand(&self, length: usize) -> Result<Option<(usize, RetirementDemand, u64)>, ValueError> {
        if length == 0 || !self.has_reserved_slot() { return Ok(None); }
        let count = length.min(self.page_items() - self.length % self.page_items()).min(self.capacity - self.length);
        let copy = count.checked_mul(size_of::<T>()).and_then(|bytes| bytes.checked_add(size_of::<usize>()))
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "reserved slice copy extent overflow"))?;
        let depth = self.next_push_depth_demand()?;
        let work = self.push_reserved_source_work_demand()?;
        Ok(Some((count, RetirementDemand { copy_bytes: copy, depth, ..Default::default() }, work)))
    }

    /// 🫴️ Places one funded prefix and returns its extent and genuine traversal receipt.
    pub fn append_borrowed_effect(&mut self, source: &[T], effect: &mut RetainedAllocationEffect<'_>)
        -> RetainedWorkOutcome<(usize, RetainedCloneProgress), ValueError>
    where T: Copy {
        fn pay(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
            if effect.performed(1)? { Ok(()) } else { Err(ValueError::literal(ValueRefusalKind::WorkLimit, "reserved slice append exceeded Work")) }
        }
        let boundary = effect.performed_boundary();
        let result = (|| {
            let Some((count, demand, work)) = self.next_bulk_append_demand(source.len())? else { return Ok((0, Default::default())); };
            if effect.grant().maximum_items == 0 || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work {
                return Ok((0, Default::default()));
            }
            let index = self.length;
            let page = index / self.page_items();
            let root_height = self.height();
            pay(effect)?;
            let mut remaining = page;
            let mut page_height = 0;
            while remaining != 0 { pay(effect)?; remaining >>= 4; page_height += 1; }
            if page_height > root_height { return Err(ValueError::invariant("reserved slice path exceeds its root height")); }
            let mut link = &mut self.root;
            for height in (0..=root_height).rev() {
                pay(effect)?;
                match link.first_mut() {
                    Some(Page::Branch { children, .. }) if height != 0 => link = &mut children[Self::slot(page, height)],
                    Some(Page::Leaf { items, .. }) => {
                        if items.capacity() - items.len() < count { return Err(ValueError::invariant("reserved slice exceeds its admitted leaf")); }
                        pay(effect)?;
                        items.extend_from_slice(&source[..count]);
                        self.length = index + count;
                        return Ok((count, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
                    }
                    _ => return Err(ValueError::invariant("reserved slice leaf is absent")),
                }
            }
            Err(ValueError::invariant("reserved slice branch exceeds its root height"))
        })();
        let work = effect.performed_since(boundary).expect("reserved slice retains its Work receipt");
        RetainedWorkOutcome { result, work }
    }
