//! 🌬️ DIN V 18599-9 monthly and annual physical wind generation report.

use super::*;

pub(super) fn check_wind_production(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    let Some(evidence) = &doc.renewables.wind_production else { return };
    let annual = CheckResult::assess(
        "din18599.9.wind.annual",
        "DIN V 18599-9:2018-09",
        ClauseId::new("DIN V 18599-9:2018-09", "9", "6"),
        SubjectRef::new("", "renewables.windProduction", copy("Wind production evidence", "Nachweis des Windstromertrags")),
        copy("Annual wind generation", "Jährlicher Windstromertrag"),
    ).annex(annex);
    let Some(output) = documented_wind_production(evidence) else {
        report.push(annual.status(CheckStatus::UnverifiedBasis).explanation(copy(
            "Record a turbine associated with the building, the twelve reference-height wind means and a documented bounded power curve with its final open class.",
            "Eine gebäudenahe Anlage, zwölf Windmonatsmittel in Referenzhöhe und eine dokumentierte Leistungskennlinie mit abschließender offener Klasse erfassen.",
        )).build());
        return;
    };
    report.push(annual.informative(Quantity::energy_kwh(output.annual_kwh)).explanation(copy(
        &format!("Total physical yield from twelve months of wind means and the class-based net power curve. Wind data: {}. Power curve: {}.", evidence.wind_source.trim(), evidence.power_source.trim()),
        &format!("Physischer Gesamtertrag aus zwölf Windmonatsmitteln und der klassierten Netto-Leistungskennlinie. Winddaten: {}. Leistungskennlinie: {}.", evidence.wind_source.trim(), evidence.power_source.trim()),
    )).build());
    for (index, energy_kwh) in output.monthly_kwh.iter().enumerate() {
        let month = index + 1;
        report.push(CheckResult::assess(
            format!("din18599.9.wind.month.{month:02}"),
            "DIN V 18599-9:2018-09",
            ClauseId::new("DIN V 18599-9:2018-09", "9", "6"),
            SubjectRef::new("", &format!("renewables.windProduction.windSpeedAt10mMps[{index}]"), copy("Monthly wind mean", "Windmonatsmittel")),
            copy(&format!("Wind generation, month {month}"), &format!("Windstromertrag, Monat {month}")),
        ).annex(annex).informative(Quantity::energy_kwh(*energy_kwh)).explanation(copy(
            &format!("The reference-height mean {:.2} m/s is adjusted to the hub height of {:.2} m. Each documented class contributes its expected share of the calendar month's net electricity.", evidence.wind_speed_at_10m_mps[index], evidence.hub_height_m),
            &format!("Das Monatsmittel von {} m/s in Referenzhöhe wird auf die Nabenhöhe von {} m umgerechnet. Jede dokumentierte Klasse trägt ihren erwarteten Anteil zum Nettostrom des Kalendermonats bei.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", evidence.wind_speed_at_10m_mps[index])), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", evidence.hub_height_m))),
        )).build());
    }
}
