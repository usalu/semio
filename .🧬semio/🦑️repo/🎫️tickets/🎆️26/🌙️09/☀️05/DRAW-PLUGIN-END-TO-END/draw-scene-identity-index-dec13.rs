const SCENE_ID_INDEX_LIMIT: usize = 1024;
const SCENE_ID_COMPARE_BYTES: usize = 64;

const fn scene_identity_order() -> [u16; SCENE_ID_INDEX_LIMIT] {
    let mut order = [0; SCENE_ID_INDEX_LIMIT];
    let mut index = 0;
    while index < order.len() {
        order[index] = index as u16;
        index += 1;
    }
    order
}

#[derive(Default)]
struct SceneIdentityComparison {
    offset: usize,
}

impl SceneIdentityComparison {
    fn advance(&mut self, left: &str, right: &str) -> Option<std::cmp::Ordering> {
        use std::cmp::Ordering;
        let shared = left.len().min(right.len());
        let stop = shared.min(self.offset + SCENE_ID_COMPARE_BYTES);
        let order = left.as_bytes()[self.offset..stop].cmp(&right.as_bytes()[self.offset..stop]);
        if order != Ordering::Equal {
            self.offset = 0;
            return Some(order);
        }
        if stop == shared {
            self.offset = 0;
            return Some(left.len().cmp(&right.len()));
        }
        self.offset = stop;
        None
    }
}

struct SceneIdentityIndex {
    positions: [[u16; SCENE_ID_INDEX_LIMIT]; 2],
    source: usize,
    width: usize,
    run: usize,
    left: usize,
    right: usize,
    output: usize,
    comparison: SceneIdentityComparison,
}

impl SceneIdentityIndex {
    fn new() -> Self {
        Self {
            positions: [scene_identity_order(), [0; SCENE_ID_INDEX_LIMIT]],
            source: 0,
            width: 1,
            run: 0,
            left: 0,
            right: 1,
            output: 0,
            comparison: SceneIdentityComparison::default(),
        }
    }

    fn sorted(&self, len: usize) -> bool {
        self.width >= len
    }

    fn position(&self, slot: usize) -> usize {
        usize::from(self.positions[self.source][slot])
    }

    fn advance<'a>(&mut self, len: usize, key: impl Fn(usize) -> &'a str) {
        use std::cmp::Ordering;
        let middle = (self.run + self.width).min(len);
        let end = (middle + self.width).min(len);
        let take_left = if self.left == middle {
            false
        } else if self.right == end {
            true
        } else {
            let Some(order) = self.comparison.advance(key(self.position(self.left)), key(self.position(self.right))) else {
                return;
            };
            order != Ordering::Greater
        };
        let cursor = if take_left { &mut self.left } else { &mut self.right };
        self.positions[1 - self.source][self.output] = self.positions[self.source][*cursor];
        *cursor += 1;
        self.output += 1;
        if self.output == len {
            self.source = 1 - self.source;
            self.width *= 2;
            self.run = 0;
            self.output = 0;
        } else if self.output == end {
            self.run = end;
        } else {
            return;
        }
        self.left = self.run;
        self.right = (self.run + self.width).min(len);
    }
}

enum SceneIdentityMatch {
    Pending,
    Missing,
    Found(usize),
}

#[derive(Default)]
struct SceneIdentitySearch {
    lower: usize,
    upper: Option<usize>,
    comparison: SceneIdentityComparison,
}

impl SceneIdentitySearch {
    fn advance<'a>(
        &mut self,
        index: &SceneIdentityIndex,
        len: usize,
        needle: &str,
        key: impl Fn(usize) -> &'a str,
    ) -> SceneIdentityMatch {
        use std::cmp::Ordering;
        let upper = *self.upper.get_or_insert(len);
        if self.lower == upper {
            *self = Self::default();
            return SceneIdentityMatch::Missing;
        }
        let middle = self.lower + (upper - self.lower) / 2;
        let position = index.position(middle);
        match self.comparison.advance(needle, key(position)) {
            Some(Ordering::Equal) => {
                *self = Self::default();
                return SceneIdentityMatch::Found(position);
            }
            Some(Ordering::Less) => self.upper = Some(middle),
            Some(Ordering::Greater) => self.lower = middle + 1,
            None => {}
        }
        SceneIdentityMatch::Pending
    }
}

