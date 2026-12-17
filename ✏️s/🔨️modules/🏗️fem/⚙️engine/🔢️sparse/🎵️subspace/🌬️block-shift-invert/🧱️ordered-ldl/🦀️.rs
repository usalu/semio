//! 🧱️ Up-looking sparse `LDLᵀ` of a permuted symmetric positive definite matrix: elimination tree and column counts, the numeric row by row factorization and the interleaved block solve, each advanced in work-budgeted slices.

const NONE: u32 = u32::MAX;

fn zeroed<T: Clone + Default>(length: usize) -> Result<Vec<T>, ()> {
    let mut values = Vec::new();
    values.try_reserve_exact(length).map_err(|_| ())?;
    values.resize(length, T::default());
    Ok(values)
}

#[cfg(test)]
#[test]
fn allocation_refusal_is_returned_without_panicking() {
    assert!(zeroed::<f64>(usize::MAX).is_err());
    assert_eq!(zeroed::<f64>(3).unwrap(), [0.0; 3]);
}

/// 🚫 Why a factorization stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LdlFault {
    /// 🔻 A pivot was not positive: the matrix is not positive definite.
    Pivot { row: usize },
}

/// 🧱️ The strictly lower triangle of a symmetric matrix by row plus its diagonal, factored as `L D Lᵀ` with unit lower `L` stored by column.
pub struct OrderedLdl {
    n: usize,
    lower_pointer: Vec<u32>,
    lower_index: Vec<u32>,
    lower_value: Vec<f64>,
    diagonal: Vec<f64>,
    parent: Vec<u32>,
    count: Vec<u32>,
    flag: Vec<u32>,
    cursor: usize,
    column_pointer: Vec<usize>,
    index: Vec<u32>,
    value: Vec<f64>,
    pivot: Vec<f64>,
    fill: Vec<u32>,
    scratch: Vec<f64>,
    pattern: Vec<u32>,
}

/// 🧭 Where a block solve stands: forward substitution, diagonal scaling or backward substitution, and the column it is at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SolveCursor {
    pub phase: u8,
    pub column: usize,
}

impl OrderedLdl {
    /// 🌱 Takes the lower triangle by row (entries strictly left of the diagonal, any order) and the diagonal.
    pub fn new(n: usize, lower_pointer: Vec<u32>, lower_index: Vec<u32>, lower_value: Vec<f64>, diagonal: Vec<f64>) -> Self {
        Self { n, lower_pointer, lower_index, lower_value, diagonal, parent: vec![NONE; n], count: vec![0; n], flag: vec![NONE; n], cursor: 0, column_pointer: Vec::new(), index: Vec::new(), value: Vec::new(), pivot: Vec::new(), fill: Vec::new(), scratch: Vec::new(), pattern: Vec::new() }
    }

    /// 🌳 Elimination tree and column counts of rows `cursor..`, until `budget` is spent; true once every row is done.
    pub fn advance_symbolic(&mut self, budget: &mut u64) -> bool {
        while self.cursor < self.n && *budget > 0 {
            let row = self.cursor;
            self.flag[row] = row as u32;
            let mut work = 1u64;
            for entry in self.lower_pointer[row] as usize..self.lower_pointer[row + 1] as usize {
                let mut at = self.lower_index[entry];
                while self.flag[at as usize] != row as u32 {
                    if self.parent[at as usize] == NONE { self.parent[at as usize] = row as u32; }
                    self.count[at as usize] += 1;
                    self.flag[at as usize] = row as u32;
                    at = self.parent[at as usize];
                    work += 1;
                }
                work += 1;
            }
            self.cursor += 1;
            *budget = budget.saturating_sub(work);
        }
        self.cursor == self.n
    }

    /// 📏 Entries of `L` below the diagonal, known once the symbolic pass is done.
    pub fn factor_entries(&self) -> usize {
        self.count.iter().fold(0usize, |total, &count| total.saturating_add(count as usize))
    }

    /// 🪣 Allocates the factor of the counted size and rewinds for the numeric pass.
    pub fn allocate(&mut self) -> Result<(), ()> {
        let mut pointer = Vec::new();
        pointer.try_reserve_exact(self.n.checked_add(1).ok_or(())?).map_err(|_| ())?;
        pointer.push(0usize);
        for &count in &self.count { pointer.push(pointer.last().copied().unwrap_or(0).checked_add(count as usize).ok_or(())?); }
        let total = pointer.last().copied().unwrap_or(0);
        let index = zeroed(total)?;
        let value = zeroed(total)?;
        let pivot = zeroed(self.n)?;
        let fill = zeroed(self.n)?;
        let scratch = zeroed(self.n)?;
        let pattern = zeroed(self.n)?;
        self.index = index;
        self.value = value;
        self.column_pointer = pointer;
        self.pivot = pivot;
        self.fill = fill;
        self.scratch = scratch;
        self.pattern = pattern;
        self.flag.fill(NONE);
        self.cursor = 0;
        Ok(())
    }

    /// 🔨 Factors rows `cursor..` until `budget` is spent; true once the factor is complete.
    pub fn advance_numeric(&mut self, budget: &mut u64) -> Result<bool, LdlFault> {
        while self.cursor < self.n && *budget > 0 {
            let row = self.cursor;
            let mut top = self.n;
            self.flag[row] = row as u32;
            let mut work = 1u64;
            for entry in self.lower_pointer[row] as usize..self.lower_pointer[row + 1] as usize {
                let mut at = self.lower_index[entry] as usize;
                self.scratch[at] += self.lower_value[entry];
                let mut length = 0;
                while self.flag[at] != row as u32 {
                    self.pattern[length] = at as u32;
                    length += 1;
                    self.flag[at] = row as u32;
                    at = self.parent[at] as usize;
                }
                while length > 0 { top -= 1; length -= 1; self.pattern[top] = self.pattern[length]; }
                work += 1;
            }
            let mut diagonal = self.diagonal[row];
            for slot in top..self.n {
                let column = self.pattern[slot] as usize;
                let multiplier = self.scratch[column];
                self.scratch[column] = 0.0;
                let start = self.column_pointer[column];
                let end = start + self.fill[column] as usize;
                for entry in start..end { self.scratch[self.index[entry] as usize] -= self.value[entry] * multiplier; }
                let l = multiplier / self.pivot[column];
                diagonal -= l * multiplier;
                self.index[end] = row as u32;
                self.value[end] = l;
                self.fill[column] += 1;
                work += (end - start) as u64 + 2;
            }
            if !(diagonal > 0.0) || !diagonal.is_finite() { return Err(LdlFault::Pivot { row }); }
            self.pivot[row] = diagonal;
            self.cursor += 1;
            *budget = budget.saturating_sub(work);
        }
        Ok(self.cursor == self.n)
    }

    /// 🧹 Drops the input triangle and the numeric scratch once the factor is complete.
    pub fn release_inputs(&mut self) {
        for vector in [&mut self.lower_index, &mut self.pattern] { *vector = Vec::new(); }
        self.lower_pointer = Vec::new();
        self.lower_value = Vec::new();
        self.diagonal = Vec::new();
        self.scratch = Vec::new();
        self.flag = Vec::new();
        self.fill = Vec::new();
        self.count = Vec::new();
        self.parent = Vec::new();
    }

    /// 🌬 Solves `L D Lᵀ X = B` in place for the `width` interleaved right-hand sides of `block` (row `i` is `block[i*width..][..width]`), columns `cursor.column..` until `budget` is spent; true once the solve is complete.
    pub fn solve(&self, block: &mut [f64], width: usize, cursor: &mut SolveCursor, budget: &mut u64) -> bool {
        let n = self.n;
        let mut local = vec![0.0f64; width];
        while *budget > 0 && cursor.phase < 3 {
            match cursor.phase {
                0 => {
                    let column = cursor.column;
                    if column == n { cursor.phase = 1; cursor.column = 0; continue; }
                    local.copy_from_slice(&block[column * width..column * width + width]);
                    let (start, end) = (self.column_pointer[column], self.column_pointer[column + 1]);
                    for entry in start..end {
                        let target = self.index[entry] as usize * width;
                        let l = self.value[entry];
                        for (slot, source) in block[target..target + width].iter_mut().zip(&local) { *slot -= l * source; }
                    }
                    cursor.column += 1;
                    *budget = budget.saturating_sub(((end - start + 1) * width) as u64);
                }
                1 => {
                    let column = cursor.column;
                    if column == n { cursor.phase = 2; cursor.column = n; continue; }
                    let scale = self.pivot[column].recip();
                    for slot in &mut block[column * width..column * width + width] { *slot *= scale; }
                    cursor.column += 1;
                    *budget = budget.saturating_sub(width as u64);
                }
                _ => {
                    if cursor.column == 0 { cursor.phase = 3; continue; }
                    let column = cursor.column - 1;
                    local.copy_from_slice(&block[column * width..column * width + width]);
                    let (start, end) = (self.column_pointer[column], self.column_pointer[column + 1]);
                    for entry in start..end {
                        let source = self.index[entry] as usize * width;
                        let l = self.value[entry];
                        for (slot, other) in local.iter_mut().zip(&block[source..source + width]) { *slot -= l * other; }
                    }
                    block[column * width..column * width + width].copy_from_slice(&local);
                    cursor.column -= 1;
                    *budget = budget.saturating_sub(((end - start + 1) * width) as u64);
                }
            }
        }
        cursor.phase == 3
    }
}
