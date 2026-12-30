//! 📏️ The buckling lengths L_cr and the lateral-torsional length L_LT of a member: the entered one, else the length its end conditions suggest, which the row names as an assumption. A row that rests on an assumption that is or can be favourable is open and never passes. See [`super`].

use super::*;

/// 🌀️ The mode a length belongs to: flexural buckling about y and z, torsional buckling and lateral-torsional buckling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BucklingMode { Y, Z, T, Lateral }

impl BucklingMode {
    /// ⌨️ The entered length; zero stands for none.
    fn entered(self, member: &AluminiumMember) -> f64 {
        match self {
            Self::Y => member.buckling_length_y,
            Self::Z => member.buckling_length_z,
            Self::T => member.buckling_length_t,
            Self::Lateral => member.ltb_length,
        }
    }

    /// 🏷️ The document field of the length.
    pub fn field(self) -> &'static str {
        match self {
            Self::Y => "bucklingLengthY",
            Self::Z => "bucklingLengthZ",
            Self::T => "bucklingLengthT",
            Self::Lateral => "ltbLength",
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            Self::Y => "L_cr,y",
            Self::Z => "L_cr,z",
            Self::T => "L_cr,T",
            Self::Lateral => "L_LT",
        }
    }

    /// ❔ Whether `member` enters no length for this mode.
    pub fn is_assumed(self, member: &AluminiumMember) -> bool { !(self.entered(member) > 0.0) }

    /// 📐️ The assumed length per member length: that of ideal end conditions without sway, for lateral-torsional buckling the distance of the ends.
    fn factor(self, support: SupportCondition) -> f64 {
        match (self, support) {
            (Self::Lateral, _) | (_, SupportCondition::SimplySupported) => 1.0,
            (_, SupportCondition::Continuous) => 0.7,
            (_, SupportCondition::Cantilever) => 2.0,
        }
    }
}

/// 📏️ The length of `mode`: the entered one, else the assumed one.
pub fn buckling_length(member: &AluminiumMember, mode: BucklingMode) -> f64 {
    if mode.is_assumed(member) { mode.factor(member.support) * member.length } else { mode.entered(member) }
}

/// 🧷️ What the lengths mean to a section: on a free outline, a channel and an angle torsional buckling couples with bending, an angle buckles about inclined axes that read both lengths, without a warping constant N_cr,T has no length, and a section that is not stiffer about y than about z does not buckle laterally.
#[derive(Clone, Copy, Debug)]
pub struct LengthUse { coupled: bool, inclined: bool, warps: bool, tips: bool }

impl LengthUse {
    pub const OUTLINE: Self = Self { coupled: true, inclined: false, warps: true, tips: true };

    pub fn of(section: &AluminiumSection) -> Self {
        let (_, i_y, i_z, _, _, _, i_w) = part_1_1::section_geometry(section);
        Self { coupled: couples(section), inclined: is_inclined(section), warps: i_w > 0.0, tips: i_y > i_z * (1.0 + 1e-9) }
    }

    /// 🗂️ The modes whose lengths the row `id` reads under `gov`: buckling lengths under compression, z in the interaction also under M_z, and L_LT under M_y of a member that is not held laterally.
    fn modes(self, id: &str, member: &AluminiumMember, gov: &part_en1990::GoverningEffects) -> Vec<BucklingMode> {
        use BucklingMode::{Lateral, T, Y, Z};
        let listed: &[BucklingMode] = match id {
            "en1999.6.3.1.fb" | "en1999.6.3.1.fb.z" if self.inclined => &[Y, Z],
            "en1999.6.3.1.fb" => &[Y],
            "en1999.6.3.1.fb.z" => &[Z],
            "en1999.6.3.1.tb" if self.coupled => &[Y, Z, T],
            "en1999.6.3.1.tb" => &[T],
            "en1999.6.3.1.haz" => &[Y, Z],
            "en1999.1-2.fire.buckling" => &[Y, Z, T, Lateral],
            "en1999.6.3.2.ltb" | "en1999.1-2.fire.ltb" => &[Lateral],
            "en1999.6.3.3.int" if self.coupled => &[Y, Z, T, Lateral],
            "en1999.6.3.3.int" => &[Y, Z, Lateral],
            _ => &[],
        };
        let pressed = gov.n_ed < 0.0;
        let read = |mode: BucklingMode| match mode {
            Y => pressed,
            Z => pressed || (id == "en1999.6.3.3.int" && gov.m_z_ed != 0.0),
            T => pressed && self.warps,
            Lateral => gov.m_y_ed != 0.0 && !member.restrained_ltb && (pressed || id != "en1999.1-2.fire.buckling"),
        };
        listed.iter().copied().filter(|mode| read(*mode)).collect()
    }

    /// 🚪️ Why the assumed length of `mode` is or can be favourable, in English and German; `None` when it is not.
    fn favourable(self, mode: BucklingMode, member: &AluminiumMember) -> Option<(&'static str, &'static str)> {
        if mode != BucklingMode::Lateral {
            return (mode.factor(member.support) < 1.0).then_some(("this is favourable", "das ist günstig"));
        }
        if !self.tips { return None; }
        if member.support == SupportCondition::Cantilever {
            return Some(("this can be favourable, because one end is free", "das kann günstig sein, weil ein Ende frei ist"));
        }
        let transverse = member.actions.iter().any(|a| a.g_k_line + a.q_k_line != 0.0 || a.local_load_k != 0.0);
        transverse.then_some(("this can be favourable, because the height at which the transverse load acts is not known", "das kann günstig sein, weil die Höhe des Angriffspunkts der Querlast nicht bekannt ist"))
    }
}

/// 🤝️ The end conditions behind the assumed length of `mode`, in English and German.
fn ends(mode: BucklingMode, support: SupportCondition) -> (&'static str, &'static str) {
    use BucklingMode::{Lateral, T};
    match (mode, support) {
        (Lateral, _) => ("fork supports at both ends and the load at the shear centre", "Gabellager an beiden Enden und Last im Schubmittelpunkt"),
        (T, SupportCondition::Continuous) => ("both ends held against twist and warping", "beide Enden gegen Verdrehen und Verwölben gehalten"),
        (T, SupportCondition::Cantilever) => ("one end held against twist and warping, the other free", "ein Ende gegen Verdrehen und Verwölben gehalten, das andere frei"),
        (T, SupportCondition::SimplySupported) => ("both ends held against twist and free to warp", "beide Enden gegen Verdrehen gehalten, Verwölben frei"),
        (_, SupportCondition::Continuous) => ("both ends fixed and held against sway", "beide Enden eingespannt und unverschieblich"),
        (_, SupportCondition::Cantilever) => ("one end fixed, the other free", "ein Ende eingespannt, das andere frei"),
        (_, SupportCondition::SimplySupported) => ("both ends pinned and held against sway", "beide Enden gelenkig und unverschieblich"),
    }
}

/// 🕳️ What a row assumes about lengths that are not entered.
#[derive(Default)]
pub struct AssumedLengths {
    /// 🗣️ Every assumed length with its end conditions in English and German, empty when none is assumed.
    pub note: (String, String),
    /// 🚪️ The modes whose assumed length is or can be favourable.
    pub open: Vec<BucklingMode>,
}

impl AssumedLengths {
    /// 🔎️ The assumptions behind the row `id` of `member` under `gov`.
    pub fn of(id: &str, lengths: LengthUse, member: &AluminiumMember, gov: &part_en1990::GoverningEffects) -> Self {
        let mut found = Self::default();
        let assumed: Vec<BucklingMode> = lengths.modes(id, member, gov).into_iter().filter(|mode| mode.is_assumed(member)).collect();
        for group in assumed.chunk_by(|a, b| (*a == BucklingMode::Lateral) == (*b == BucklingMode::Lateral)) {
            found.name(group, lengths, member);
        }
        found
    }

    /// 🗣️ Adds the note of `group`, modes with the same assumed length.
    fn name(&mut self, group: &[BucklingMode], lengths: LengthUse, member: &AluminiumMember) {
        let join = |parts: Vec<&'static str>, between: &str| parts.join(between);
        let symbols = join(group.iter().map(|mode| mode.symbol()).collect(), " = ");
        let mut held: Vec<_> = group.iter().map(|mode| ends(*mode, member.support)).collect();
        held.dedup();
        let (what, what_de) = if group[0] == BucklingMode::Lateral { ("unrestrained length", "Gabellagerungslänge") } else { ("buckling length", "Knicklänge") };
        let (length, length_de) = in_both(format!("{:.2} m = {:.1}·L", buckling_length(member, group[0]), group[0].factor(member.support)), &[]);
        self.note.0.push_str(&format!("; {symbols} = {length} is an assumption, because no {what} is entered: {}", join(held.iter().map(|end| end.0).collect(), ", ")));
        self.note.1.push_str(&format!("; {symbols} = {length_de} ist eine Annahme, weil keine {what_de} eingegeben ist: {}", join(held.iter().map(|end| end.1).collect(), ", ")));
        if let Some((why, why_de)) = lengths.favourable(group[0], member) {
            let names: Vec<(String, String)> = group.iter().map(|mode| field_name(&format!("members[id={}].{}", member.id, mode.field()))).collect();
            let named = |pick: fn(&(String, String)) -> &str| names.iter().map(pick).collect::<Vec<_>>().join("', '");
            let (fields, fields_de) = (named(|name| &name.0), named(|name| &name.1));
            self.note.0.push_str(&format!("; {why}, so the row is open until '{fields}' is entered"));
            self.note.1.push_str(&format!("; {why_de}, daher bleibt die Zeile offen, bis '{fields_de}' eingegeben ist"));
            self.open.extend_from_slice(group);
        }
    }

    /// 🩹️ The fields to enter for a row within its limit; a row above it has failed whatever is entered in the unfavourable direction.
    pub fn remedies(&self, member: &AluminiumMember, u: f64) -> Vec<Remedy> {
        if !semio_s_plugin_norm_compliance::within_limit(u) { return Vec::new(); }
        self.open.iter().map(|mode| Remedy::advisory(
            SubjectRef::new(&member.id, format!("members[id={}].{}", member.id, mode.field()), member_label(&member.id)),
            if *mode == BucklingMode::Lateral {
                loc("Enter the unrestrained length L_LT; a free end and a load above the shear centre need an effective length that covers them.", "Gabellagerungslänge L_LT eingeben; ein freies Ende und eine Last über dem Schubmittelpunkt brauchen eine wirksame Länge, die sie erfasst.")
            } else {
                loc(&format!("Enter the buckling length {} of the structure.", mode.symbol()), &format!("Knicklänge {} des Tragwerks eingeben.", mode.symbol()))
            },
        )).collect()
    }
}
