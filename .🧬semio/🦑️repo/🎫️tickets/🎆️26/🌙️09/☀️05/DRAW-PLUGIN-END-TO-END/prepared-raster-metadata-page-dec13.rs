    pub fn next_push_page_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.len >= PREPARED_RENDER_METADATA_ITEMS { return Err(ValueError::invariant("prepared raster metadata is full")) }
        let index = self.head.checked_add(self.len).ok_or_else(|| ValueError::invariant("prepared raster metadata index overflow"))? % PREPARED_RENDER_METADATA_ITEMS;
        let bytes = if self.pages[index / PREPARED_RENDER_METADATA_PAGE_ITEMS].is_some() { 0 } else { size_of::<PreparedFixedPage<T>>() };
        Ok(semio_framework_value::RetirementDemand { copy_bytes: bytes, capacity_bytes: bytes, depth: 1, ..Default::default() })
    }

    pub fn next_push_page_ready(&self) -> bool {
        self.next_push_page_demand().is_ok_and(|demand| demand.capacity_bytes == 0)
    }

    pub fn prepare_next_push_page(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let demand = self.next_push_page_demand()?;
        if demand.capacity_bytes == 0 { return Ok(None) }
        let grant = effect.grant();
        if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? == 0 || effect.actual().is_some() { return Ok(None) }
        if !effect.performed(1)? { return Err(ValueError::invariant("prepared raster metadata work refused")) }
        let index = (self.head + self.len) % PREPARED_RENDER_METADATA_ITEMS / PREPARED_RENDER_METADATA_PAGE_ITEMS;
        let layout = std::alloc::Layout::new::<PreparedFixedPage<T>>();
        *effect.actual() = Some(0);
        let raw = unsafe { std::alloc::alloc(layout) }.cast::<PreparedFixedPage<T>>();
        if raw.is_null() { return Err(ValueError::invariant("prepared raster metadata allocation refused")) }
        unsafe { raw.write(PreparedFixedPage::default()); }
        *effect.actual() = Some(layout.size());
        self.pages[index] = Some(unsafe { Box::from_raw(raw) });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: layout.size(), retained_capacity_bytes: layout.size(), ..Default::default() }))
    }

