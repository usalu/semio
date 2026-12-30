//! 🧭️ Chooses exactly one authored representation for an original BRep export.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target<'a> {
    Unique,
    Exact(&'a str),
    Choose,
}

pub(crate) enum Source { Pending, Absent, Available, Damaged }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resolution { Pending, Export(usize), NoSource, MissingTarget, Damaged, Choose }

#[derive(Default)]
pub(crate) struct Scan {
    pub(crate) index: usize,
    candidate: Option<usize>,
    damaged: bool,
}

impl Scan {
    /// ⏭️ Resolves one authored row without opening attachments on unselected rows.
    pub(crate) fn step(&mut self, target: Target<'_>, row_id: Option<&str>, probe: impl FnOnce() -> Source) -> Resolution {
        if target == Target::Choose { return Resolution::Choose; }
        let Some(row_id) = row_id else {
            return if matches!(target, Target::Exact(_)) { Resolution::MissingTarget }
            else if let Some(index) = self.candidate { Resolution::Export(index) }
            else if self.damaged { Resolution::Damaged }
            else { Resolution::NoSource };
        };
        let index = self.index;
        if let Target::Exact(id) = target {
            self.index += 1;
            return if id == row_id { Resolution::Export(index) } else { Resolution::Pending };
        }
        let source = probe();
        if matches!(source, Source::Pending) { return Resolution::Pending; }
        self.index += 1;
        match source {
            Source::Pending => unreachable!(),
            Source::Absent => {}
            Source::Damaged => self.damaged = true,
            Source::Available if self.candidate.is_some() => return Resolution::Choose,
            Source::Available => self.candidate = Some(index),
        }
        Resolution::Pending
    }
}

#[cfg(test)]
#[path = "🧪️scan.rs"]
mod tests;
