//! 🪢️ Approximate minimum degree ordering of a symmetric pattern over a quotient graph, advanced in work-budgeted slices.

const NONE: u32 = u32::MAX;

/// 🪢️ A fill-reducing elimination order: each step eliminates the variable of least approximate external degree, turns it into an element and updates its neighbours' degrees with the AMD bound `min(d + |Lp|, |A| + |Lp| + Σ|Le \ Lp|)`. The same order a sparse direct solver of the pattern would pick, deterministic for equal degrees (last linked first).
pub struct MinimumDegree {
    n: usize,
    adjacent: Vec<Vec<u32>>,
    elements: Vec<Vec<u32>>,
    members: Vec<Vec<u32>>,
    alive: Vec<bool>,
    dead: Vec<bool>,
    degree: Vec<u32>,
    head: Vec<u32>,
    next: Vec<u32>,
    previous: Vec<u32>,
    lowest: usize,
    mark: Vec<u32>,
    stamp: u32,
    weight_mark: Vec<u32>,
    weight_stamp: u32,
    weight: Vec<u32>,
    order: Vec<u32>,
    started: bool,
}

impl MinimumDegree {
    /// 🌱 An empty graph of `n` variables; rows are supplied with [`Self::set_row`].
    pub fn new(n: usize) -> Self {
        Self { n, adjacent: vec![Vec::new(); n], elements: vec![Vec::new(); n], members: vec![Vec::new(); n], alive: vec![true; n], dead: vec![false; n], degree: vec![0; n], head: vec![NONE; n + 1], next: vec![NONE; n], previous: vec![NONE; n], lowest: 0, mark: vec![0; n], stamp: 0, weight_mark: vec![0; n], weight_stamp: 0, weight: vec![0; n], order: Vec::with_capacity(n), started: false }
    }

    /// 📥 Declares the sorted, duplicate-free off-diagonal neighbours of `row`.
    pub fn set_row(&mut self, row: usize, neighbours: Vec<u32>) {
        self.adjacent[row] = neighbours;
    }

    fn unlink(&mut self, variable: usize) {
        let (previous, next) = (self.previous[variable], self.next[variable]);
        if previous == NONE { self.head[self.degree[variable] as usize] = next; } else { self.next[previous as usize] = next; }
        if next != NONE { self.previous[next as usize] = previous; }
    }

    fn link(&mut self, variable: usize, degree: u32) {
        self.degree[variable] = degree;
        let head = self.head[degree as usize];
        self.previous[variable] = NONE;
        self.next[variable] = head;
        if head != NONE { self.previous[head as usize] = variable as u32; }
        self.head[degree as usize] = variable as u32;
        self.lowest = self.lowest.min(degree as usize);
    }

    fn start(&mut self) {
        self.lowest = self.n;
        for variable in (0..self.n).rev() {
            let degree = self.adjacent[variable].len() as u32;
            self.link(variable, degree);
        }
        self.started = true;
    }

    /// ⏭ Eliminates variables until `budget` work units are spent; true once the order is complete.
    pub fn advance(&mut self, budget: &mut u64) -> bool {
        if !self.started { self.start(); }
        while self.order.len() < self.n && *budget > 0 {
            let work = self.eliminate();
            *budget = budget.saturating_sub(work);
        }
        self.order.len() == self.n
    }

    fn eliminate(&mut self) -> u64 {
        while self.head[self.lowest] == NONE { self.lowest += 1; }
        let pivot = self.head[self.lowest] as usize;
        self.unlink(pivot);
        let mut work = 2u64;
        self.stamp += 1;
        let stamp = self.stamp;
        self.mark[pivot] = stamp;
        let mut reach: Vec<u32> = Vec::new();
        for &variable in &self.adjacent[pivot] {
            work += 1;
            if self.alive[variable as usize] && self.mark[variable as usize] != stamp { self.mark[variable as usize] = stamp; reach.push(variable); }
        }
        for element in std::mem::take(&mut self.elements[pivot]) {
            let element = element as usize;
            if self.dead[element] { continue; }
            for &variable in &std::mem::take(&mut self.members[element]) {
                work += 1;
                if self.alive[variable as usize] && self.mark[variable as usize] != stamp { self.mark[variable as usize] = stamp; reach.push(variable); }
            }
            self.dead[element] = true;
        }
        self.alive[pivot] = false;
        self.adjacent[pivot] = Vec::new();
        self.order.push(pivot as u32);
        self.weight_stamp += 1;
        let weight_stamp = self.weight_stamp;
        let mut touched: Vec<u32> = Vec::new();
        for &variable in &reach {
            for &element in &self.elements[variable as usize] {
                let element = element as usize;
                work += 1;
                if self.dead[element] { continue; }
                if self.weight_mark[element] != weight_stamp { self.weight_mark[element] = weight_stamp; self.weight[element] = self.members[element].len() as u32; touched.push(element as u32); }
                self.weight[element] = self.weight[element].saturating_sub(1);
            }
        }
        for &element in &touched {
            if self.weight[element as usize] == 0 { self.dead[element as usize] = true; self.members[element as usize] = Vec::new(); }
        }
        let size = reach.len() as u32;
        let remaining = (self.n - self.order.len()) as u32;
        for &variable in &reach {
            let variable = variable as usize;
            self.unlink(variable);
            let mut adjacent = std::mem::take(&mut self.adjacent[variable]);
            adjacent.retain(|&other| self.alive[other as usize] && self.mark[other as usize] != stamp);
            let mut elements = std::mem::take(&mut self.elements[variable]);
            elements.retain(|&element| !self.dead[element as usize]);
            work += (adjacent.len() + elements.len()) as u64 + 1;
            let external: u32 = elements.iter().map(|&element| self.weight[element as usize]).sum();
            let degree = (adjacent.len() as u32 + size.saturating_sub(1) + external).min(self.degree[variable] + size.saturating_sub(1)).min(remaining.saturating_sub(1));
            elements.push(pivot as u32);
            self.adjacent[variable] = adjacent;
            self.elements[variable] = elements;
            self.link(variable, degree);
        }
        self.members[pivot] = reach;
        work
    }

    /// 🧭 The elimination order, `order[new] = old`, once complete.
    pub fn into_order(self) -> Vec<u32> {
        self.order
    }
}
