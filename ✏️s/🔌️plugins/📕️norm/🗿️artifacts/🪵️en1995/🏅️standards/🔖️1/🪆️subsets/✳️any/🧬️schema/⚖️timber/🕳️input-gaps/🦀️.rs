//! 🕳️ Input gaps of the EN 1995 timber checks: an input that is not positive or outside its range and would make a demand or a whole check disappear is a failed check that names the field; an input whose zero means "none" is said. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::CheckStatus;

type Copy2 = (&'static str, &'static str);

const POSITIVE: Copy2 = ("must be greater than zero", "muss größer als null sein");
const SERVICE_CLASS: Copy2 = ("must be 1, 2 or 3", "muss 1, 2 oder 3 sein");
const WHOLE_MEMBER: Copy2 = ("every check of the member and of the tapers, cut-outs and floors on it", "alle Nachweise des Bauteils und der Verjüngungen, Ausschnitte und Decken darauf");
const CAPACITY: Copy2 = ("the load-carrying capacity of the connection", "die Tragfähigkeit der Verbindung");

/// 🔢️ Whether a value can enter a check as a size, a count or a load: finite and above zero.
pub fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// 🕳️ One input the checks cannot do without: its field, whether it is usable, the part and clause that read it, its name, its rule and what cannot be verified without it.
pub struct Need {
    leaf: &'static str,
    pub met: bool,
    clause: Copy2,
    name: Copy2,
    rule: Copy2,
    lost: Copy2,
}

pub fn need(leaf: &'static str, value: f64, clause: Copy2, name: Copy2, lost: Copy2) -> Need {
    Need { leaf, met: positive(value), clause, name, rule: POSITIVE, lost }
}

/// 🏷️ The document row an input belongs to.
pub struct Owner<'a> {
    pub annex: AnnexChoice,
    pub collection: &'static str,
    pub id: &'a str,
    pub label: (&'a str, &'a str),
}

impl Owner<'_> {
    pub fn subject(&self, leaf: &str) -> SubjectRef {
        SubjectRef::new(self.id, format!("{}[id={}].{leaf}", self.collection, self.id), loc(self.label.0, self.label.1))
    }

    pub fn check(&self, id: String, clause: Copy2, leaf: &str, title: LocalizedCopy) -> CheckBuilder {
        let section = if clause.1.starts_with(|c: char| c.is_ascii_digit()) { format!("§{}", clause.1) } else { format!("Annex {}", clause.1) };
        CheckResult::assess(id, clause.0, ClauseId::new(clause.0, &section, clause.1), self.subject(leaf), title).annex(self.annex)
    }

    /// 🚧️ One failed check for every need that is not met.
    pub fn gaps(&self, needs: &[Need]) -> Vec<CheckResult> {
        needs
            .iter()
            .filter(|need| !need.met)
            .map(|need| {
                let (en, de) = (format!("{} {}", need.name.0, need.rule.0), format!("{} {}", need.name.1, need.rule.1));
                self.check(format!("en1995.input.{}.{}.{}", self.collection, need.leaf, self.id), need.clause, need.leaf, loc(&format!("Missing input: {}", need.name.0), &format!("Fehlende Eingabe: {}", need.name.1)))
                    .explanation(loc(&format!("{en}; without it these cannot be verified: {}.", need.lost.0), &format!("{de}; sonst nicht nachweisbar: {}.", need.lost.1)))
                    .status(CheckStatus::Fail)
                    .remedy(Remedy::advisory(self.subject(need.leaf), loc(&format!("Correct the input. {en}."), &format!("Eingabe korrigieren. {de}."))))
                    .build()
            })
            .collect()
    }

    /// ⭕️ The note that an input of zero means "none", so that the check named by `topic` does not apply.
    pub fn none(&self, topic: &str, clause: Copy2, leaf: &str, title: Copy2, text: Copy2) -> CheckResult {
        self.check(format!("en1995.scope.{topic}.{}", self.id), clause, leaf, loc(title.0, title.1)).not_applicable(loc(text.0, text.1)).build()
    }

    /// ❔️ The note that a check named by `topic` lacks the basis for a verdict, with the input that would give it.
    pub fn unverified(&self, topic: &str, clause: Copy2, leaf: &str, title: Copy2, text: (&str, &str), remedy: Copy2) -> CheckResult {
        self.check(format!("en1995.scope.{topic}.{}", self.id), clause, leaf, loc(title.0, title.1))
            .explanation(loc(text.0, text.1))
            .status(CheckStatus::UnverifiedBasis)
            .remedy(Remedy::advisory(self.subject(leaf), loc(remedy.0, remedy.1)))
            .build()
    }
}

/// 📐️ Whether the section, the span and the service class of a member allow any check.
pub fn measurable(m: &TimberMember, service_class_valid: bool) -> bool {
    [m.b_m, m.h_m, m.span_m].into_iter().all(positive) && service_class_valid
}

/// 🏛️ Whether both buckling lengths of a member are entered.
pub fn braced(m: &TimberMember) -> bool {
    positive(m.buckling_length_y_m) && positive(m.buckling_length_z_m)
}

/// 🔁️ The number of load cycles of a footbridge girder over its design life; `None` without a cycle count or a design life.
pub fn fatigue_cycles(m: &TimberMember) -> Option<f64> {
    (positive(m.bridge_n_obs) && positive(m.bridge_t_l_years)).then(|| (m.bridge_n_obs * m.bridge_t_l_years).max(1.0))
}

const IDLE_TITLE: Copy2 = ("Action without a load", "Einwirkung ohne Last");
const IDLE_REMEDY: Copy2 = ("Enter the load of the action or remove it.", "Last der Einwirkung eingeben oder die Einwirkung entfernen.");

/// 💤️ Whether an action holds neither a load nor a force.
fn idle(a: &CharacteristicAction) -> bool {
    [a.q_line_n_per_m, a.f_point_n, a.m_k_nm, a.v_k_n, a.n_k_n, a.n_t_k_n, a.f_c90_k_n].into_iter().all(|value| value == 0.0)
}

/// 🪶️ Whether a member carries nothing but its own weight: no action with a load or a force and, for a footbridge, no crowd.
pub fn unloaded(m: &TimberMember) -> bool {
    m.actions.iter().all(idle) && !(m.role == MemberRole::Bridge && positive(m.bridge_crowd_per_m2))
}

/// ✋️ The reason why a check of a load effect of an [`unloaded`] member gives no pass.
pub const NO_ACTION: Copy2 = ("the member has no action, only its own weight is calculated", "das Bauteil hat keine Einwirkung, gerechnet ist nur sein Eigengewicht");

/// 🪶️ The open row on the forces a typed entity takes from an [`unloaded`] member.
pub fn unloaded_member(owner: &Owner<'_>, m: &TimberMember) -> Option<CheckResult> {
    unloaded(m).then(|| {
        owner.unverified(
            &format!("actions.{}", owner.collection),
            ("EN 1990", "4.1"),
            "memberId",
            ("Actions of the member", "Einwirkungen des Bauteils"),
            (&format!("The forces come from the member {}, which has no action; only its own weight is calculated.", m.id), &format!("Die Schnittgrößen kommen vom Bauteil {}, das keine Einwirkung hat; gerechnet ist nur sein Eigengewicht.", m.id)),
            ("Enter the permanent and variable actions of the member.", "Ständige und veränderliche Einwirkungen des Bauteils eingeben."),
        )
    })
}

/// 🧮️ Facts derived by the calculation owner for member validation.
pub struct MemberGapFacts {
    pub service_class_valid: bool,
    pub ultimate_compression: bool,
    pub ultimate_bearing: bool,
    pub self_weight_covered: bool,
    pub superseded_forces: bool,
}

/// 🕳️ What a member lacks for its checks under the derived facts of its actions.
pub fn member_gaps(annex: AnnexChoice, m: &TimberMember, facts: MemberGapFacts) -> Vec<CheckResult> {
    let owner = Owner { annex, collection: "members", id: &m.id, label: (&m.label_en, &m.label_de) };
    const GEOMETRY: Copy2 = ("EN 1995-1-1", "1");
    let service = Need { leaf: "serviceClass", met: facts.service_class_valid, clause: ("EN 1995-1-1", "2.3.1.3"), name: ("Service class", "Nutzungsklasse"), rule: SERVICE_CLASS, lost: WHOLE_MEMBER };
    let mut needs = vec![
        need("bM", m.b_m, GEOMETRY, ("Section width b", "Querschnittsbreite b"), WHOLE_MEMBER),
        need("hM", m.h_m, GEOMETRY, ("Section depth h", "Querschnittshöhe h"), WHOLE_MEMBER),
        need("spanM", m.span_m, GEOMETRY, ("Span or height of the member", "Spannweite oder Höhe des Bauteils"), WHOLE_MEMBER),
        service,
    ];
    if !measurable(m, facts.service_class_valid) {
        return owner.gaps(&needs);
    }
    if facts.ultimate_compression {
        let lost = ("compression with buckling and the residual section under a normal force", "Druck mit Knicken und der Restquerschnitt unter Normalkraft");
        needs.push(need("bucklingLengthYM", m.buckling_length_y_m, ("EN 1995-1-1", "6.3.2"), ("Buckling length about y", "Knicklänge um y"), lost));
        needs.push(need("bucklingLengthZM", m.buckling_length_z_m, ("EN 1995-1-1", "6.3.2"), ("Buckling length about z", "Knicklänge um z"), lost));
    }
    if facts.ultimate_bearing {
        needs.push(need("bearingLengthM", m.bearing_length_m, ("EN 1995-1-1", "6.1.5"), ("Bearing length", "Aufstandslänge"), ("compression perpendicular to the grain", "Druck quer zur Faser")));
    }
    let bridge = m.role == MemberRole::Bridge;
    if bridge {
        let fatigue = ("the fatigue of the girder", "die Ermüdung des Trägers");
        needs.push(need("bridgeCrowdPerM2", m.bridge_crowd_per_m2, ("EN 1995-2", "B"), ("Crowd density", "Personendichte"), ("the crowd load, fatigue, accelerations and deflection", "Personenlast, Ermüdung, Beschleunigungen und Durchbiegung")));
        needs.push(need("bridgeNObs", m.bridge_n_obs, ("EN 1995-2", "6.2"), ("Number of load cycles per year", "Anzahl der Lastwechsel je Jahr"), fatigue));
        needs.push(need("bridgeTLYears", m.bridge_t_l_years, ("EN 1995-2", "6.2"), ("Design life", "Nutzungsdauer"), fatigue));
    }
    let mut out = owner.gaps(&needs);
    let analysed = |acts: fn(&CharacteristicAction) -> bool| m.actions.iter().any(|a| a.q_line_n_per_m == 0.0 && a.f_point_n == 0.0 && acts(a));
    if analysed(|a| a.v_k_n != 0.0 && a.f_c90_k_n == 0.0) {
        out.push(owner.unverified(
            "bearing",
            ("EN 1995-1-1", "6.1.5"),
            "actions",
            ("Bearing force of the entered forces", "Auflagerkraft der eingegebenen Schnittgrößen"),
            ("An action is entered as a shear force without a bearing force F_c,90; compression perpendicular to the grain is not verified for it.", "Eine Einwirkung ist als Querkraft ohne Auflagerkraft F_c,90 eingegeben; Druck quer zur Faser ist dafür nicht nachgewiesen."),
            ("Enter the bearing force F_c,90 of the action.", "Auflagerkraft F_c,90 der Einwirkung eingeben."),
        ));
    }
    if unloaded(m) {
        out.push(owner.unverified(
            "actions",
            ("EN 1990", "4.1"),
            "actions",
            ("Actions of the member", "Einwirkungen des Bauteils"),
            ("No action with a load or a force is entered. Only the weight of the member is calculated, so no check of a load effect passes.", "Es ist keine Einwirkung mit einer Last oder Schnittgröße eingegeben. Gerechnet ist nur das Eigengewicht des Bauteils, deshalb gilt kein Nachweis einer Lastwirkung als erfüllt."),
            ("Enter the permanent and variable actions of the member.", "Ständige und veränderliche Einwirkungen des Bauteils eingeben."),
        ));
    } else if m.actions.iter().any(idle) {
        out.push(owner.unverified("actions", ("EN 1990", "4.1"), "actions", IDLE_TITLE, ("An action has neither a load nor a force and changes no verdict; the zero may be meant or forgotten.", "Eine Einwirkung hat weder eine Last noch eine Schnittgröße und ändert keinen Nachweis; die Null kann gewollt oder vergessen sein."), IDLE_REMEDY));
    }
    if analysed(|a| a.m_k_nm == 0.0 && a.v_k_n != 0.0) || m.role != MemberRole::Column && analysed(|a| a.m_k_nm != 0.0 && a.v_k_n == 0.0) {
        out.push(owner.unverified(
            "internal-forces",
            ("EN 1990", "4.1"),
            "actions",
            ("Moment and shear force of an action", "Moment und Querkraft einer Einwirkung"),
            ("An action is entered with only one of moment and shear force; the other one counts as zero, which may be meant or forgotten.", "Eine Einwirkung ist nur mit Moment oder nur mit Querkraft eingegeben; die andere Größe zählt als null, was gewollt oder vergessen sein kann."),
            ("Enter the moment and the shear force of the action.", "Moment und Querkraft der Einwirkung eingeben."),
        ));
    }
    let vibrates = matches!(m.role, MemberRole::Floor | MemberRole::Bridge);
    let line_mass = positive(m.mass_kg_per_m) || !vibrates && facts.self_weight_covered;
    if !line_mass || m.role == MemberRole::Floor && !positive(m.mass_kg_per_m2) {
        out.push(owner.unverified(
            "mass",
            ("EN 1990", "4.1.2"),
            if line_mass { "massKgPerM2" } else { "massKgPerM" },
            ("Mass of the member", "Masse des Bauteils"),
            ("A mass is not entered. The weight and the vibration then follow from the bare timber section or from the other mass; the layers it carries are missing.", "Eine Masse ist nicht eingegeben. Gewicht und Schwingung folgen dann aus dem bloßen Holzquerschnitt oder aus der anderen Masse; die getragenen Schichten fehlen."),
            ("Enter the mass with all layers.", "Masse mit allen Schichten eingeben."),
        ));
    }
    if facts.superseded_forces {
        out.push(owner.unverified(
            "forces",
            ("EN 1990", "4.1"),
            "actions",
            ("Forces entered next to a load", "Schnittgrößen neben einer Last"),
            ("An action has a load and a larger moment, shear or bearing force; the evaluation follows the load, the larger force is not verified.", "Eine Einwirkung hat eine Last und dazu ein größeres Moment, eine größere Querkraft oder Auflagerkraft; der Nachweis folgt der Last, die größere Schnittgröße ist nicht nachgewiesen."),
            ("Enter the forces as an action of their own.", "Schnittgrößen als eigene Einwirkung eingeben."),
        ));
    }
    if !bridge && analysed(|a| a.m_k_nm != 0.0) {
        out.push(owner.unverified(
            "deflection",
            ("EN 1995-1-1", "7.2"),
            "actions",
            ("Deflection from entered moments", "Durchbiegung aus eingegebenen Momenten"),
            ("An action is entered as a moment without a line or point load; its deflection is not verified.", "Eine Einwirkung ist als Moment ohne Strecken- oder Einzellast eingegeben; ihre Durchbiegung ist nicht nachgewiesen."),
            ("Enter the action as a line or point load.", "Einwirkung als Strecken- oder Einzellast eingeben."),
        ));
    }
    if !positive(m.fire_duration_s) {
        out.push(owner.none(
            "fire",
            ("EN 1995-1-2", "4.2"),
            "fireDurationS",
            ("Fire resistance", "Feuerwiderstand"),
            ("The fire duration is zero: no fire resistance is required and none is verified.", "Die Branddauer ist null: Es ist kein Feuerwiderstand gefordert und keiner nachgewiesen."),
        ));
    }
    out
}

/// 🔩️ What the load-carrying capacity of a connection reads.
pub fn connection_needs(c: &TimberConnection, service_class_valid: bool) -> Vec<Need> {
    use semio_s_artifact_norm_en1995_model::FastenerType;
    const DOWEL: Copy2 = ("EN 1995-1-1", "8.2");
    let mut out = vec![
        Need { leaf: "actions", met: c.actions.iter().any(|a| a.f_k_n.is_finite() && a.f_k_n != 0.0), clause: DOWEL, name: ("The actions of the connection", "Die Einwirkungen der Verbindung"), rule: ("must contain a force other than zero", "müssen eine Kraft ungleich null enthalten"), lost: CAPACITY },
        Need { leaf: "serviceClass", met: service_class_valid, clause: ("EN 1995-1-1", "2.3.1.3"), name: ("Service class", "Nutzungsklasse"), rule: SERVICE_CLASS, lost: CAPACITY },
        need("rows", f64::from(c.rows), DOWEL, ("Number of fastener rows", "Anzahl der Verbindungsmittelreihen"), CAPACITY),
        Need { leaf: "number", met: c.number > 0 && c.number >= c.rows, clause: DOWEL, name: ("Number of fasteners", "Anzahl der Verbindungsmittel"), rule: ("must be at least one per row", "muss mindestens eins je Reihe sein"), lost: CAPACITY },
        need("shearPlanes", f64::from(c.shear_planes), DOWEL, ("Number of shear planes", "Anzahl der Scherfugen"), CAPACITY),
        need("diameterM", c.diameter_m, DOWEL, ("Fastener diameter d", "Durchmesser d"), ("the load-carrying capacity and the spacings of the connection", "die Tragfähigkeit und die Abstände der Verbindung")),
        need("t1M", c.t1_m, DOWEL, ("Thickness t₁", "Dicke t₁"), CAPACITY),
        need("fUK", c.f_u_k, DOWEL, ("Tensile strength f_u,k of the fastener", "Zugfestigkeit f_u,k des Verbindungsmittels"), CAPACITY),
    ];
    if !c.steel_plate || c.fastener_type == FastenerType::Screw {
        out.push(need("t2M", c.t2_m, DOWEL, ("Thickness t₂", "Dicke t₂"), CAPACITY));
    }
    out
}

pub fn connection_gaps(annex: AnnexChoice, c: &TimberConnection, service_class_valid: bool, load_across_grain: bool) -> Vec<CheckResult> {
    let owner = Owner { annex, collection: "connections", id: &c.id, label: (&c.label_en, &c.label_de) };
    let mut out = owner.gaps(&connection_needs(c, service_class_valid));
    if load_across_grain {
        out.push(owner.unverified(
            "splitting",
            ("EN 1995-1-1", "8.1.4"),
            "loadAngleRad",
            ("Splitting under a load at an angle to the grain", "Aufspalten bei einer Kraft unter einem Winkel zur Faser"),
            ("The load has a part across the grain. Splitting of the member needs its depth and the distance of the fasteners to the loaded edge; a connection has no fields for them, and it is not verified.", "Die Kraft hat einen Anteil quer zur Faser. Der Nachweis gegen Aufspalten braucht die Höhe des Bauteils und den Abstand der Verbindungsmittel zum beanspruchten Rand; eine Verbindung hat dafür keine Felder, und er ist nicht geführt."),
            ("Verify the splitting as design case T-78.", "Das Aufspalten als Einzelnachweis T-78 führen."),
        ));
    }
    if c.actions.iter().any(|a| a.f_k_n == 0.0) && c.actions.iter().any(|a| a.f_k_n != 0.0) {
        out.push(owner.unverified("actions", ("EN 1990", "4.1"), "actions", IDLE_TITLE, ("An action of the connection has the force zero and changes no verdict; the zero may be meant or forgotten.", "Eine Einwirkung der Verbindung hat die Kraft null und ändert keinen Nachweis; die Null kann gewollt oder vergessen sein."), IDLE_REMEDY));
    }
    out
}
