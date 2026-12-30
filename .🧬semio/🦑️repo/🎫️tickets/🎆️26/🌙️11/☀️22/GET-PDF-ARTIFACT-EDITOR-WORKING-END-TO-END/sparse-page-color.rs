type PageColor = [f64; 3];
const WHITE: PageColor = [1.0; 3];
const COLORS_PER_TILE: usize = 256;
const TILES_PER_INDEX: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CanvasError { Range, Capacity, Cancelled }

type ColorTile = Vec<PageColor>;
type TileIndex = Vec<Option<ColorTile>>;

struct SparseColors {
    indices: Vec<Option<TileIndex>>,
    length: usize,
}

impl SparseColors {
    fn new(length: usize) -> Result<Self, CanvasError> {
        if length == 0 || length > 40_000_000 { return Err(CanvasError::Range); }
        let count = length.div_ceil(COLORS_PER_TILE).div_ceil(TILES_PER_INDEX);
        let mut indices = Vec::new();
        indices.try_reserve_exact(count).map_err(|_| CanvasError::Capacity)?;
        indices.resize_with(count, || None);
        Ok(Self {indices, length})
    }

    fn color(&self, index: usize) -> Option<PageColor> {
        if index >= self.length { return None; }
        let tile = index / COLORS_PER_TILE;
        Some(self.indices[tile / TILES_PER_INDEX].as_ref()
            .and_then(|group| group[tile % TILES_PER_INDEX].as_ref())
            .map_or(WHITE, |colors| colors[index % COLORS_PER_TILE]))
    }

    fn color_mut(&mut self, index: usize, capacity: usize) -> Result<&mut PageColor, CanvasError> {
        if index >= self.length { return Err(CanvasError::Range); }
        let tile = index / COLORS_PER_TILE;
        let group = tile / TILES_PER_INDEX;
        let position = tile % TILES_PER_INDEX;
        let index_missing = self.indices[group].is_none();
        let tile_missing = self.indices[group].as_ref().is_none_or(|slots| slots[position].is_none());
        let index_bytes = size_of::<Option<ColorTile>>() * TILES_PER_INDEX * usize::from(index_missing);
        let tile_length = COLORS_PER_TILE.min(self.length - tile * COLORS_PER_TILE);
        let bytes = tile_length * size_of::<PageColor>() * usize::from(tile_missing);
        if index_bytes + bytes > capacity { return Err(CanvasError::Capacity); }

        if index_missing {
            let mut slots = Vec::new();
            slots.try_reserve_exact(TILES_PER_INDEX).map_err(|_| CanvasError::Capacity)?;
            slots.resize_with(TILES_PER_INDEX, || None);
            if tile_missing { slots[position] = Some(Self::new_tile(tile_length)?); }
            self.indices[group] = Some(slots);
        } else if tile_missing {
            let colors = Self::new_tile(tile_length)?;
            self.indices[group].as_mut().expect("present index")[position] = Some(colors);
        }
        let colors = self.indices[group].as_mut().expect("admitted index")[position].as_mut().expect("admitted tile");
        Ok(&mut colors[index % COLORS_PER_TILE])
    }

    fn new_tile(length: usize) -> Result<ColorTile, CanvasError> {
        let mut tile = Vec::new();
        tile.try_reserve_exact(length).map_err(|_| CanvasError::Capacity)?;
        tile.resize(length, WHITE);
        Ok(tile)
    }

    fn retained_bytes(&self) -> usize {
        let index_bytes = self.indices.capacity() * size_of::<Option<TileIndex>>();
        self.indices.iter().flatten().fold(index_bytes, |total, slots| {
            total + slots.capacity() * size_of::<Option<ColorTile>>() +
            slots.iter().flatten().map(|pixels| pixels.capacity() * size_of::<PageColor>()).sum::<usize>()
        })
    }
}
