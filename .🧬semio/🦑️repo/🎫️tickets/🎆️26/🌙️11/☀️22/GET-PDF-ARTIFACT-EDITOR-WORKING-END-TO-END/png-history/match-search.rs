#[derive(Clone, Copy)]
enum MatchStep {
    Candidate,
    Compare(usize),
    FinishCandidate(usize),
    Complete,
}

struct MatchSearch {
    position: usize,
    floor: usize,
    limit: usize,
    candidate: u32,
    visited: usize,
    best: (usize,usize),
    step: MatchStep,
}

impl MatchSearch {
    fn new(position: usize, end: usize, candidate: u32) -> Self {
        Self {
            position,
            floor: position.saturating_sub(WINDOW - 1),
            limit: end.saturating_sub(position).min(MAX_MATCH),
            candidate,
            visited: 0,
            best: (0,0),
            step: MatchStep::Candidate,
        }
    }

    /// 🧭 Compares at most one byte pair per work unit against an unchanged block and chain.
    fn advance(&mut self, budget: usize, previous: &[u32], tags: &[u32], mut read: impl FnMut(usize) -> u8)
        -> (usize, Option<(usize, usize)>)
    {
        let mut spent = 0;
        while spent < budget && !matches!(self.step, MatchStep::Complete) {
            spent += 1;
            let source = self.candidate as usize;
            let slot = source & (WINDOW - 1);
            self.step = match self.step {
                MatchStep::Candidate => {
                    if self.limit == 0 || self.visited == MAX_CHAIN || self.candidate == u32::MAX ||
                        source < self.floor || source >= self.position || tags.get(slot) != Some(&self.candidate)
                    {
                        MatchStep::Complete
                    } else {
                        MatchStep::Compare(0)
                    }
                }
                MatchStep::Compare(length) => {
                    if read(source + length) != read(self.position + length) {
                        MatchStep::FinishCandidate(length)
                    } else if length + 1 == self.limit {
                        MatchStep::FinishCandidate(length + 1)
                    } else {
                        MatchStep::Compare(length + 1)
                    }
                }
                MatchStep::FinishCandidate(length) => {
                    if length > self.best.0 { self.best = (length, self.position - source); }
                    if length == self.limit {
                        MatchStep::Complete
                    } else if let Some(&next) = previous.get(slot) {
                        self.candidate = next;
                        self.visited += 1;
                        MatchStep::Candidate
                    } else {
                        MatchStep::Complete
                    }
                }
                MatchStep::Complete => break,
            };
        }
        let result = matches!(self.step, MatchStep::Complete).then_some(self.best);
        (spent,result)
    }
}
