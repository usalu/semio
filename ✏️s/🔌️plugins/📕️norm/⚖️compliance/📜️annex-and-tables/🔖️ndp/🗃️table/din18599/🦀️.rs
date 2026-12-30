//! 🗃️ Static NDP rows of din18599 generated from `🔣️.json` by the ticket codegen; sorted by id. Edit the JSON, not this file.

use semio_s_plugin_norm_ndp_model::NdpValue::*;
use semio_s_plugin_norm_ndp_model::{c, own, NdpEntry};

const S0: &str = "DIN V 18599";
const S1: &str = "GModG";
const S2: &str = "consolidated text read on 2026-12-23";
const S3: &str = "W/m2K";

/// 📊️ Registered NDPs and table cells of din18599.
pub const ROWS: &[NdpEntry] = &[
    own("ndp.din18599.comparison.cooling-to-heating", S0, "comparison value, no clause", "Q_C,nd / Q_H,nd", Number(0.5), Number(0.5), "", "DIN V 18599 sets no limit here; the report shows this share of the heating demand beside the cooling demand.", "DIN V 18599 nennt hier keinen Grenzwert; der Bericht zeigt diesen Anteil des Heizwärmebedarfs neben dem Kühlbedarf."),
    own("ndp.din18599.comparison.dhw.distribution", S0, "comparison value, no clause", "distribution loss / useful hot-water energy", Number(0.2), Number(0.2), "", "DIN V 18599 sets no limit here; this allowance enters the comparison value of the hot-water system.", "DIN V 18599 nennt hier keinen Grenzwert; dieser Zuschlag geht in den Vergleichswert der Trinkwarmwasseranlage ein."),
    own("ndp.din18599.comparison.dhw.distribution-floor", S0, "comparison value, no clause", "smallest distribution loss allowance", Number(30.0), Number(30.0), "kWh/a", "DIN V 18599 sets no limit here; this allowance enters the comparison value of the hot-water system.", "DIN V 18599 nennt hier keinen Grenzwert; dieser Zuschlag geht in den Vergleichswert der Trinkwarmwasseranlage ein."),
    own("ndp.din18599.comparison.dhw.storage", S0, "comparison value, no clause", "storage loss / useful hot-water energy", Number(0.25), Number(0.25), "", "DIN V 18599 sets no limit here; this allowance enters the comparison value of the hot-water system.", "DIN V 18599 nennt hier keinen Grenzwert; dieser Zuschlag geht in den Vergleichswert der Trinkwarmwasseranlage ein."),
    own("ndp.din18599.comparison.dhw.storage-floor", S0, "comparison value, no clause", "smallest storage loss allowance", Number(50.0), Number(50.0), "kWh/a", "DIN V 18599 sets no limit here; this allowance enters the comparison value of the hot-water system.", "DIN V 18599 nennt hier keinen Grenzwert; dieser Zuschlag geht in den Vergleichswert der Trinkwarmwasseranlage ein."),
    own("ndp.din18599.comparison.heating-efficiency", S0, "comparison value, no clause", "overall heating system efficiency", Number(0.85), Number(0.85), "", "DIN V 18599 sets no limit here; the report shows this value beside the calculated system efficiency.", "DIN V 18599 nennt hier keinen Grenzwert; der Bericht zeigt diesen Wert neben dem berechneten Anlagenwirkungsgrad."),
    own("ndp.din18599.comparison.lighting.office", S0, "comparison value, no clause", "lighting power per area, office use", Number(12.0), Number(12.0), "W/m2", "DIN V 18599 sets no limit here; the report shows this value beside the entered lighting power for office use.", "DIN V 18599 nennt hier keinen Grenzwert; der Bericht zeigt diesen Wert neben der erfassten Beleuchtungsleistung für Büronutzung."),
    own("ndp.din18599.comparison.lighting.school", S0, "comparison value, no clause", "lighting power per area, school use", Number(15.0), Number(15.0), "W/m2", "DIN V 18599 sets no limit here; the report shows this value beside the entered lighting power for school use.", "DIN V 18599 nennt hier keinen Grenzwert; der Bericht zeigt diesen Wert neben der erfassten Beleuchtungsleistung für Schulnutzung."),
    own("ndp.din18599.comparison.lighting.wfh", S0, "comparison value, no clause", "lighting power per area, residential use", Number(10.0), Number(10.0), "W/m2", "DIN V 18599 sets no limit here; the report shows this value beside the entered lighting power for residential use.", "DIN V 18599 nennt hier keinen Grenzwert; der Bericht zeigt diesen Wert neben der erfassten Beleuchtungsleistung für Wohnnutzung."),
    c("ndp.din18599.f-x.attic", S0, "temperature correction factors", "F_x unheated attic", Number(0.5), "", "DIN V 18599-2:2018-09"),
    c("ndp.din18599.f-x.ground", S0, "temperature correction factors", "F_x ground", Number(0.6), "", "DIN V 18599-2:2018-09"),
    c("ndp.din18599.f-x.unheated", S0, "temperature correction factors", "F_x unheated room", Number(0.5), "", "DIN V 18599-2:2018-09"),
    c("ndp.din18599.gmodg.annex1.delta-u-wb", S0, "Annex 1 item 2", "dU_WB,Ref", Number(0.05), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex1.u.door", S0, "Annex 1 item 1.7", "U_Ref exterior door", Number(1.8), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex1.u.ground-unheated", S0, "Annex 1 item 1.2", "U_Ref component to ground or unheated rooms", Number(0.35), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex1.u.roof", S0, "Annex 1 item 1.3", "U_Ref roof, top ceiling, wall to attic", Number(0.2), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex1.u.roof-dome", S0, "Annex 1 item 1.6", "U_Ref rooflight dome", Number(2.7), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex1.u.roof-glazing", S0, "Annex 1 item 1.5", "U_Ref roof window, glass roof, rooflight strip", Number(1.4), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex1.u.wall-outdoor", S0, "Annex 1 item 1.1", "U_Ref exterior wall, ceiling to outdoor air", Number(0.28), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex1.u.window", S0, "Annex 1 item 1.4", "U_Ref window, glazed door", Number(1.3), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.curtain-wall.normal", S0, "Annex 3 no. 3", "mean U curtain-wall, at least 19 degC", Number(1.5), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.curtain-wall.reduced", S0, "Annex 3 no. 3", "mean U curtain-wall, 12 to below 19 degC", Number(3.0), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.opaque.normal", S0, "Annex 3 no. 1", "mean U opaque, at least 19 degC", Number(0.28), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.opaque.reduced", S0, "Annex 3 no. 1", "mean U opaque, 12 to below 19 degC", Number(0.5), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.roof-glazing.normal", S0, "Annex 3 no. 4", "mean U roof-glazing, at least 19 degC", Number(2.5), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.roof-glazing.reduced", S0, "Annex 3 no. 4", "mean U roof-glazing, 12 to below 19 degC", Number(3.1), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.transparent.normal", S0, "Annex 3 no. 2", "mean U transparent, at least 19 degC", Number(1.5), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.transparent.reduced", S0, "Annex 3 no. 2", "mean U transparent, 12 to below 19 degC", Number(2.8), S3, S1).ed(S2),
    c("ndp.din18599.gmodg.annex3.weight", S0, "Annex 3", "weight to unheated rooms (attics excepted) or ground", Number(0.5), "", S1).ed(S2),
    c("ndp.din18599.gmodg.section15.primary-energy-factor", S0, "§15 (1), §18 (1)", "Q_P / Q_P,Ref", Number(0.55), "", S1).ed(S2),
    c("ndp.din18599.gmodg.section16.ratio", S0, "§16", "H'_T / H'_T,Ref", Number(1.0), "", S1).ed(S2),
];
