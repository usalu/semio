//! 🧭️ Chooses exactly one authored representation for an original BRep export.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target<'a> {
    Unique,
    Exact(&'a str),
    Choose,
}

/// 🎯️ The local surface selection takes precedence over the inspector representation.
pub(crate) fn target<'a>(selected: &'a [String], active: Option<&'a str>) -> Target<'a> {
    let mut surfaces = selected.iter().filter_map(|id| id.strip_prefix("surface:"));
    match (surfaces.next(), surfaces.next()) {
        (Some(id), None) => Target::Exact(id),
        (Some(_), Some(_)) => Target::Choose,
        _ => active.filter(|id| !id.is_empty()).map_or(Target::Unique, Target::Exact),
    }
}

pub(crate) enum Source { Absent, Available, Damaged }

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
        self.index += 1;
        if let Target::Exact(id) = target {
            return if id == row_id { Resolution::Export(index) } else { Resolution::Pending };
        }
        match probe() {
            Source::Absent => {}
            Source::Damaged => self.damaged = true,
            Source::Available if self.candidate.is_some() => return Resolution::Choose,
            Source::Available => self.candidate = Some(index),
        }
        Resolution::Pending
    }
}
