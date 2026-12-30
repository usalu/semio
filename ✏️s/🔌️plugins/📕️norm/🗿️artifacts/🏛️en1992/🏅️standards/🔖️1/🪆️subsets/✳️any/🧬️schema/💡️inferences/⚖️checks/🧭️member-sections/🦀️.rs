//! 🧭️ EN 1992 member sections: the section of a member in the situation and bending direction of each combination, its bending resistance and the combination governing it.

use super::*;

/// 💪 Governing combination of a situation for bending with axial force and its resistance (N·m): the largest [`Face::flexure_ratio`] with the coincident normal force on the section of its situation and bending direction (EN 1992-1-1 6.1).
pub fn governing_flexure<'a>(effects: &'a [DesignEffects], sit: &str, sections: &Sections) -> Option<(&'a DesignEffects, f64)> {
    let e = governing_by(effects, sit, |e| sections.at(e).flexure_ratio(e.m_ed, e.n_ed))?;
    Some((e, sections.at(e).m_rd(e.n_ed)))
}

/// 🧭 The member section seen from its compression face in one situation: the compressed fibre is at +z and the tension steel below the centroid, whichever way the member bends.
#[derive(Clone, Debug)]
pub struct Face {
    pub accidental: bool,
    pub hogging: bool,
    pub sec: Sec,
    pub geo: Geo,
    solved: std::cell::RefCell<Vec<(f64, f64)>>,
    opposed: std::cell::RefCell<Vec<(f64, f64)>>,
}

impl Face {
    /// 💪 Bending resistance M_Rd (N·m, at least 1) at the normal force `n_ed` (N, tension positive), solved once per normal force for every check that reads it.
    pub fn m_rd(&self, n_ed: f64) -> f64 {
        let known = self.solved.borrow().iter().find(|(n, _)| *n == n_ed).map(|(_, m_rd)| *m_rd);
        known.unwrap_or_else(|| {
            let m_rd = member_m_rd_nm(&self.sec, n_ed).max(1.0);
            self.solved.borrow_mut().push((n_ed, m_rd));
            m_rd
        })
    }

    /// 🧵 The normal force `n_ed` (N, tension positive) beyond the resistance of the section as |N_Ed| and the largest force it carries, `None` while bending can be verified with it.
    pub fn axial_excess(&self, n_ed: f64) -> Option<(f64, f64)> {
        if self.m_rd(n_ed) > 1.0 { None } else { self.sec.axial_excess(-n_ed) }
    }

    /// ⚖️ The least and the largest moment (N·m) in the bending direction of the face that balance `n_ed`, where bending without a moment does not: steel on one side only carries a normal force with an eccentricity. `None` where every moment up to M_Rd is balanced (6.1).
    pub fn needed_moments(&self, n_ed: f64) -> Option<(f64, f64)> {
        if n_ed == 0.0 || self.m_rd(n_ed) <= 1.0 {
            return None;
        }
        let known = self.opposed.borrow().iter().find(|(n, _)| *n == n_ed).map(|(_, m)| *m);
        let opposed = known.unwrap_or_else(|| {
            let m = member_m_rd_nm(&self.sec.flipped(), n_ed);
            self.opposed.borrow_mut().push((n_ed, m));
            m
        });
        (opposed < -1.0).then(|| (-opposed, self.m_rd(n_ed)))
    }

    /// 📈 |M_Ed| / M_Rd(N_Ed); |N_Ed| / N_Rd for a normal force that the section cannot carry at any moment, also without one; for a section that needs a moment beside N_Ed also the distance of a smaller M_Ed from the middle of [`Face::needed_moments`] over half their range (6.1).
    pub fn flexure_ratio(&self, m_ed: f64, n_ed: f64) -> f64 {
        if let Some((n, n_rd)) = self.axial_excess(n_ed) {
            return n / n_rd.max(1.0);
        }
        match self.needed_moments(n_ed) {
            Some((least, most)) => ((least + most - 2.0 * m_ed.abs()) / (most - least).max(1.0)).max(m_ed.abs() / most),
            None => m_ed.abs() / self.m_rd(n_ed),
        }
    }
}

/// 🧭 The [`Face`]s of a member that its combinations need: persistent or accidental design strengths, sagging or hogging bending, with punching also the hogging one over the column; the persistent sagging one always exists and comes first.
#[derive(Clone, Debug)]
pub struct Sections(Vec<Face>);

impl Sections {
    pub fn of(doc: &En1992Snapshot, member: &RcMember, f_ck: f64, f_yk: f64, e_s: f64, annex: AnnexChoice, effects: &[DesignEffects]) -> Self {
        let keys = effects.iter().fold(vec![(false, false)], |mut keys, e| {
            for key in [(e.is_accidental(), e.is_hogging()), (e.is_accidental(), e.is_hogging() || member.punching.is_some())] {
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
            keys
        });
        Self(keys.into_iter().map(|(accidental, hogging)| {
            let sagging = member_section_in(doc, member, f_ck, f_yk, e_s, annex, accidental);
            let sec = if hogging { sagging.flipped() } else { sagging };
            Face { accidental, hogging, geo: Geo::of(&sec, member), sec, solved: Default::default(), opposed: Default::default() }
        }).collect())
    }

    /// 🧭 The face of a situation and bending direction, `None` when no combination needs it.
    pub fn face(&self, accidental: bool, hogging: bool) -> Option<&Face> {
        self.0.iter().find(|f| f.accidental == accidental && f.hogging == hogging)
    }

    /// 🧭 The face that `effect` is held against.
    pub fn at(&self, effect: &DesignEffects) -> &Face {
        self.face(effect.is_accidental(), effect.is_hogging()).unwrap_or(&self.0[0])
    }

    /// 🧱 The persistent sagging face, for the checks of the gross section.
    pub fn sagging(&self) -> &Face {
        &self.0[0]
    }

    /// 🕳️ The face over the column of a slab for the punching force of `effect`: the top layers carry the tension there whatever sign its moment has, `None` without any top steel.
    pub fn over_column(&self, effect: &DesignEffects) -> Option<&Face> {
        self.face(effect.is_accidental(), true).filter(|face| face.geo.a_s > 0.0)
    }

    /// 🧱 The persistent faces that an ultimate combination bends, the sagging one without any.
    pub fn bent(&self, effects: &[DesignEffects]) -> Vec<&Face> {
        let bent: Vec<&Face> = self.0.iter().filter(|f| !f.accidental && effects.iter().any(|e| e.situation == "uls" && e.is_hogging() == f.hogging)).collect();
        if bent.is_empty() { vec![self.sagging()] } else { bent }
    }

    /// 📏 The face of the span-to-depth limit: the clamped end of a cantilever, the span of other members (EN 1992-1-1 7.4.2(2)).
    pub fn spanning(&self, member: &RcMember) -> &Face {
        self.face(false, member.support == SupportCondition::Cantilever).unwrap_or(self.sagging())
    }
}

/// 🧮️ The combinations of a member and the sections they are held against, `None` without its concrete or reinforcement grade; views read the numbers of the checks from it.
pub fn member_design(doc: &En1992Snapshot, member: &RcMember) -> Option<(Vec<DesignEffects>, Sections)> {
    let (concrete, steel) = (doc.concrete(&member.concrete_grade_id)?, doc.reinforcement(&member.reinforcement_grade_id)?);
    let effects = combine_member_actions(member, &doc.action_factors());
    let sections = Sections::of(doc, member, concrete.f_ck, steel.f_yk, steel.e_s, doc.annex, &effects);
    Some((effects, sections))
}
