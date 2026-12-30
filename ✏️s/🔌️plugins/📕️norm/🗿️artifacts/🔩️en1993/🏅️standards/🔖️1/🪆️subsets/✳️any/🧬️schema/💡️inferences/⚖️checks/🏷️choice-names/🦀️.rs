//! 🏷️ English and German names of the choices of a steel document, as the snapshot schema labels them, for sentences and drawing labels: a stored key never stands in a text.

use semio_s_artifact_norm_en1993_model::{ActionKind, BuiltUpKind, FrameNodeSupport, JointKind, JointRowType, LatticeKind, ParametricShape, RestraintSupport, SectionKind, SteelMemberType, StiffenerShape, WarpingSupport};

/// 🏷️ A choice with an English and a German name.
pub trait ChoiceNames {
    fn names(self) -> (&'static str, &'static str);
}

macro_rules! choice_names {
    ($($kind:ident { $($choice:ident => $en:literal, $de:literal;)+ })+) => {
        $(impl ChoiceNames for $kind {
            fn names(self) -> (&'static str, &'static str) {
                match self {
                    $(Self::$choice => ($en, $de),)+
                }
            }
        })+

        /// 📋️ Type, stored key, English and German name of every choice above.
        pub const CHOICE_NAMES: &[(&str, &str, &str, &str)] = &[$($((stringify!($kind), stringify!($choice), $en, $de),)+)+];
    };
}

choice_names! {
    ActionKind {
        Permanent => "Permanent (G)", "Ständig (G)";
        Imposed => "Imposed (Q)", "Nutzlast (Q)";
        Wind => "Wind (W)", "Wind (W)";
        Snow => "Snow (S)", "Schnee (S)";
        Accidental => "Accidental (A)", "Außergewöhnlich (A)";
    }
    BuiltUpKind {
        Laced => "Laced", "Gegliedert mit Gitter";
        Battened => "Battened", "Gegliedert mit Bindeblechen";
        Closely => "Closely spaced", "Eng gestellt";
    }
    FrameNodeSupport {
        Free => "Free", "Frei";
        Pinned => "Pinned (translations fixed, rotation free)", "Gelenkig (Verschiebungen gehalten, Drehung frei)";
        Fixed => "Fixed (translations and rotation fixed)", "Eingespannt (Verschiebungen und Drehung gehalten)";
        Roller => "Roller (vertical translation fixed)", "Rollenlager (vertikale Verschiebung gehalten)";
    }
    JointKind {
        Bolted => "Bolted", "Geschraubt";
        Welded => "Welded", "Geschweißt";
        EndPlate => "End plate", "Stirnplatte";
        BasePlate => "Base plate", "Fußplatte";
    }
    JointRowType {
        Extended => "Extended part above the beam flange", "Überstand oberhalb des Trägerflanschs";
        FirstBelow => "First row below the tension flange", "Erste Reihe unter dem Zugflansch";
        Inner => "Other inner row", "Weitere innere Reihe";
    }
    LatticeKind {
        Unset => "None", "Keine";
        Leg => "Leg", "Eckstiel";
        Diagonal => "Diagonal", "Diagonale";
        Redundant => "Redundant member", "Füllstab";
    }
    ParametricShape {
        WeldedI => "Welded I-section", "Geschweißter I-Querschnitt";
        Rhs => "Rectangular hollow section", "Rechteck-Hohlprofil";
        Chs => "Circular hollow section", "Kreis-Hohlprofil";
        Angle => "Angle section (equal or unequal legs)", "Winkelprofil (gleich- oder ungleichschenklig)";
    }
    RestraintSupport {
        Fork => "Fork (laterally and torsionally held, warping free)", "Gabellagerung (seitlich und gegen Verdrehen gehalten, Wölbung frei)";
        Fixed => "Fixed (warping and lateral rotation restrained)", "Einspannung (Wölbung und seitliche Verdrehung behindert)";
    }
    SectionKind {
        RolledI => "Rolled I-section", "Gewalzter I-Querschnitt";
        WeldedI => "Welded I-section", "Geschweißter I-Querschnitt";
        Hss => "Hollow section", "Hohlprofil";
        Chs => "Circular hollow section", "Kreis-Hohlprofil";
        Angle => "Angle section (equal or unequal legs)", "Winkelprofil (gleich- oder ungleichschenklig)";
    }
    SteelMemberType {
        Beam => "Beam", "Träger";
        Column => "Column", "Stütze";
        BeamColumn => "Beam-column", "Biegedruckstab";
        Brace => "Brace", "Verband";
        Tie => "Tie", "Zugstab";
    }
    StiffenerShape {
        None => "No transverse stiffener", "Keine Quersteife";
        Flat => "Flat bar", "Flachstahl";
        Tee => "Tee section", "T-Profil";
        Angle => "Angle section", "Winkelprofil";
    }
    WarpingSupport {
        Fork => "Fork supports", "Gabellagerung";
        Fixed => "Both ends restrained against warping", "Beidseitig wölbbehindert";
        FixedFork => "Restrained at the start, fork at the end", "Wölbbehindert am Anfang, Gabellagerung am Ende";
        Cantilever => "Cantilever, restrained at the start", "Kragarm, am Anfang eingespannt";
    }
}

/// 🏷️ The English name of a choice.
pub fn choice_en(choice: impl ChoiceNames) -> &'static str {
    choice.names().0
}

/// 🏷️ The German name of a choice.
pub fn choice_de(choice: impl ChoiceNames) -> &'static str {
    choice.names().1
}

/// 🔗️ The English and German words for a calculated stiffness or strength class of a joint (EN 1993-1-8 5.2.2 and 5.2.3); the stiffness classes read like the choice of the assumed class.
pub fn joint_class(class: &str) -> (&'static str, &'static str) {
    match class {
        "rigid" => ("rigid", "starr"),
        "full" => ("full strength", "volltragfähig"),
        "partial" => ("partial strength", "teiltragfähig"),
        "pinned" | "nominally-pinned" => ("nominally pinned", "gelenkig"),
        _ => ("semi-rigid", "verformbar"),
    }
}

/// 🔩️ The English and German words for a known role of a joint plate; a role of the user's own stays as entered.
pub fn plate_role(role: &str) -> (&str, &str) {
    match role {
        "finPlate" => ("fin plate", "Fahnenblech"),
        "webCover" => ("web cover plate", "Steglasche"),
        "flangeCover" => ("flange cover plate", "Flanschlasche"),
        other => (other, other),
    }
}
