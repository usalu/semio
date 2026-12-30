#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColorReserve { Index(usize), Tile(usize) }

impl ColorReserve {
    fn bytes(self) -> usize {
        match self {
            Self::Index(slots) => slots * size_of::<Option<ColorTile>>(),
            Self::Tile(samples) => samples * size_of::<PageColor>(),
        }
    }
}

impl SparseColors {
    fn next_reservation(&self, index: usize) -> Result<Option<ColorReserve>, CanvasError> {
        if index >= self.length { return Err(CanvasError::Range); }
        let tile = index / COLORS_PER_TILE;
        let group = tile / TILES_PER_INDEX;
        let Some(slots) = self.indices[group].as_ref() else { return Ok(Some(ColorReserve::Index(TILES_PER_INDEX))); };
        if slots[tile % TILES_PER_INDEX].is_some() { return Ok(None); }
        Ok(Some(ColorReserve::Tile(COLORS_PER_TILE.min(self.length - tile*COLORS_PER_TILE))))
    }

    fn reserve_next(&mut self, index: usize, reservation: ColorReserve) -> Result<usize, CanvasError> {
        let tile = index / COLORS_PER_TILE;
        let group = tile / TILES_PER_INDEX;
        match reservation {
            ColorReserve::Index(slots) => {
                let mut index = Vec::new();
                index.try_reserve_exact(slots).map_err(|_| CanvasError::Capacity)?;
                index.resize_with(slots, || None);
                let actual = index.capacity() * size_of::<Option<ColorTile>>();
                self.indices[group] = Some(index);
                Ok(actual)
            }
            ColorReserve::Tile(samples) => {
                let colors = Self::new_tile(samples)?;
                let actual = colors.capacity() * size_of::<PageColor>();
                self.indices[group].as_mut().expect("a tile has a funded group")[tile % TILES_PER_INDEX] = Some(colors);
                Ok(actual)
            }
        }
    }

    fn resident_mut(&mut self, index: usize) -> Option<&mut PageColor> {
        if index >= self.length { return None; }
        let tile = index / COLORS_PER_TILE;
        self.indices[tile / TILES_PER_INDEX].as_mut()?[tile % TILES_PER_INDEX].as_mut()?.get_mut(index % COLORS_PER_TILE)
    }
}

#[derive(Clone, Copy)]
struct PixelBlend { index: usize, channels: [f64;3], alpha: f64 }

#[derive(Default, Debug)]
struct BlendBudget { work: usize, capacity: usize }

#[derive(Default, Debug, PartialEq, Eq)]
struct BlendReceipt {
    visited: usize, composited: usize, work: usize, allocated: usize, complete: bool,
}

#[derive(Debug)]
struct BlendFailure { error: CanvasError, receipt: BlendReceipt }

#[derive(Default)]
struct PaidSparseBlend { next: usize, pending: Option<PixelBlend> }

impl PaidSparseBlend {
    fn advance(
        &mut self,
        colors: &mut SparseColors,
        page_width: usize,
        mask: &Mask,
        clips: &[Mask],
        multiply: bool,
        maximum: BlendBudget,
        paint: impl Fn(usize, usize) -> Option<[f64;4]>,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<BlendReceipt, BlendFailure> {
        let mut receipt = BlendReceipt::default();
        let result = (|| {
            while receipt.work < maximum.work {
                if cancelled() { return Err(CanvasError::Cancelled); }
                if let Some(pixel) = self.pending {
                    if let Some(reservation) = colors.next_reservation(pixel.index)? {
                        if reservation.bytes() > maximum.capacity.saturating_sub(receipt.allocated) { break; }
                        receipt.work += 1;
                        receipt.allocated += colors.reserve_next(pixel.index, reservation)?;
                        if receipt.allocated > maximum.capacity { return Err(CanvasError::Capacity); }
                    } else {
                        let resident = colors.resident_mut(pixel.index).ok_or(CanvasError::Range)?;
                        for (channel, value) in resident.iter_mut().zip(pixel.channels) {
                            let over = if multiply { *channel * value } else { value };
                            *channel += (over - *channel) * pixel.alpha;
                        }
                        self.pending = None;
                        receipt.composited += 1;
                        receipt.work += 1;
                    }
                    continue;
                }

                if self.next == mask.len() { break; }
                let (column, row) = (self.next % mask.width, self.next / mask.width);
                self.next += 1;
                receipt.visited += 1;
                receipt.work += 1;
                let coverage = mask.at_local(column, row);
                if !(coverage > 0.0) { continue; }
                let (x, y) = (mask.left + column, mask.top + row);
                let clipped = clips.iter().fold(1.0, |share, clip| share * clip.at(x,y).min(1.0));
                if clipped <= 0.0 { continue; }
                let Some([r,g,b,a]) = paint(x,y) else { continue; };
                let index = y.checked_mul(page_width).and_then(|row| row.checked_add(x)).filter(|index| *index < colors.length)
                    .ok_or(CanvasError::Range)?;
                self.pending = Some(PixelBlend { index, channels: [r,g,b], alpha: (coverage.min(1.0)*a*clipped).clamp(0.0,1.0) });
            }
            Ok(())
        })();
        receipt.complete = self.pending.is_none() && self.next == mask.len();
        match result {
            Ok(()) => Ok(receipt),
            Err(error) => Err(BlendFailure { error, receipt }),
        }
    }
}
