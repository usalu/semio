//! 🌙️ EN 16798-1 Annex B airflow during an unoccupied period.

use semio_s_plugin_norm_compliance::{AnnexChoice, ndp_number};

/// ⏲️ The longest purge before occupancy that counts [h], EN 16798-1 B.3.1.5.
pub(super) fn purge_window_h() -> f64 {
    ndp_number("ndp.en16798-1.unoccupied.purge-window", AnnexChoice::En)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum AirflowEvidence {
    NonResidentialPurge {
        zone_volume_m3: f64,
        minutes_before_occupancy: f64,
    },
    NonResidentialSetback {
        room_area_m2: f64,
    },
    ResidentialSetback {
        dwelling_area_m2: f64,
        basis_l_s_m2: Option<f64>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum AirflowAssessment {
    Checked { required_m3_h: f64, meets: bool },
    MissingPurge,
    Unverified,
}

/// 🌬️ Assess one documented zone flush, room setback or dwelling setback.
pub(super) fn assess_unoccupied_airflow(
    annex_b: bool,
    evidence: AirflowEvidence,
    delivered_m3_h: f64,
) -> AirflowAssessment {
    if !annex_b || !delivered_m3_h.is_finite() || delivered_m3_h < 0.0 {
        return AirflowAssessment::Unverified;
    }
    let required_m3_h = match evidence {
        AirflowEvidence::NonResidentialPurge {
            zone_volume_m3,
            minutes_before_occupancy,
        } if positive(zone_volume_m3) && positive(minutes_before_occupancy) => {
            zone_volume_m3 / (minutes_before_occupancy.min(purge_window_h() * 60.0) / 60.0)
        }
        AirflowEvidence::NonResidentialPurge {
            zone_volume_m3,
            minutes_before_occupancy: 0.0,
        } if positive(zone_volume_m3) => return AirflowAssessment::MissingPurge,
        AirflowEvidence::NonResidentialSetback { room_area_m2 } if positive(room_area_m2) => {
            room_area_m2 * (ndp_number("ndp.en16798-1.unoccupied.nonresidential-min", AnnexChoice::En) * 3.6)
        }
        AirflowEvidence::ResidentialSetback {
            dwelling_area_m2,
            basis_l_s_m2: Some(basis),
        } if positive(dwelling_area_m2) && positive(basis) => {
            dwelling_area_m2 * basis * 3.6
        }
        _ => return AirflowAssessment::Unverified,
    };
    if !positive(required_m3_h) {
        return AirflowAssessment::Unverified;
    }
    let roundoff = required_m3_h * (4.0 * f64::EPSILON);
    AirflowAssessment::Checked {
        required_m3_h,
        meets: delivered_m3_h >= required_m3_h - roundoff,
    }
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}
