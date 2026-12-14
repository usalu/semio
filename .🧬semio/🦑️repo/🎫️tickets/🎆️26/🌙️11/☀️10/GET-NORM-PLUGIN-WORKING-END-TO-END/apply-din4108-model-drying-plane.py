from hashlib import sha256
from pathlib import Path
from io import BytesIO
import json
import os
import sys
import tarfile
import tempfile

paths=[Path(p) for p in json.loads(sys.argv[1])]
before=[p.read_bytes() for p in paths]
assert [sha256(b).hexdigest() for b in before]==[
    "31afa86c9cea04d04bb2ae5c9ab0d1c55f958c4d36957fa0a3a48ff6c4516e23",
    "1353772b64318d945c7913417792520b13bb103faea1f3b1affacc2559913132",
    "5976c39280e42be1d886a1e14e79842c9e4d3db8030c1875ebfb6402f2a856aa",
    "7f4fe4960c3bb9fc8626c0a7ca8e5ed9175eaae635048763febe2e4d4a614f42",
]
annex,catalogue,schema,report=[b.decode() for b in before]

def change(s,old,new):
    assert s.count(old)==1,old
    return s.replace(old,new)

annex=change(annex,
'''    let profile = annex_a_winter_profile(layers)?;
    let total = *profile.sd_m.last()?;''',
'''    period_balance_from_profile(&annex_a_winter_profile(layers)?, exposure)
}

pub(super) fn period_balance_from_profile(profile: &VapourProfile, exposure: AnnexADryingExposure) -> Option<AnnexAPeriodBalance> {
    let total = *profile.sd_m.last()?;''')
annex=change(annex,'/// 🗺️ The elevation exclusion', '''/// 🧮️ Finds the unique minimum pressure gap at an eligible internal cold-side interface.
fn least_cold_side_pressure_gap_pa(profile: &VapourProfile, first: usize) -> Option<(usize, f64)> {
    let last = profile.sd_m.len().checked_sub(1)?;
    if first == 0 || first >= last || !profile.planes.is_empty()
        || profile.sd_m[0] != 0.0 || profile.p_pa.len() != last + 1
        || profile.p_sat_pa.len() != last + 1
        || profile.sd_m.windows(2).any(|pair| !pair[1].is_finite() || pair[1] <= pair[0])
    {
        return None;
    }
    let mut selected = (first, f64::INFINITY);
    let mut tied = false;
    for index in first..last {
        let pressure = profile.p_pa[index];
        let gap = profile.p_sat_pa[index] - pressure;
        if !gap.is_finite() || pressure < 0.0 || gap < 0.0 {
            return None;
        }
        if gap < selected.1 {
            selected = (index, gap);
            tied = false;
        } else if gap == selected.1 {
            tied = true;
        }
    }
    (!tied).then_some(selected)
}

/// ☀️ Potential evaporation from the selected interface under the recorded Annex A exposure.
pub(super) fn model_drying_reserve(profile: &VapourProfile, first: usize, exposure: AnnexADryingExposure) -> Option<(usize, f64, f64)> {
    let (index, gap) = least_cold_side_pressure_gap_pa(profile, first)?;
    let inside = profile.sd_m[index];
    let outside = profile.sd_m.last()? - inside;
    let factor = DELTA_0_KG_M_S_PA * (exposure.pressure_pa() - ANNEX_A_SUMMER_BOUNDARY_PA);
    let capacity = factor * (inside.recip() + outside.recip()) * ANNEX_A_PERIOD_SECONDS;
    capacity.is_finite().then_some((index, gap, capacity))
}

/// 🗺️ The elevation exclusion''')

catalogue=change(catalogue,
'''        InputChoice::new("balance", "Annual drying reserve balance", "Jährliche Trocknungsreservebilanz"),''',
'''        InputChoice::new("balance", "Recorded annual drying reserve balance", "Dokumentierte jährliche Trocknungsreservebilanz"),
        InputChoice::new("model", "Calculate reserve from the layer stack", "Trocknungsreserve aus dem Schichtenaufbau berechnen"),''')
catalogue=change(catalogue,
'''    InputSpec::number("reserve_mc",''',
'''    InputSpec::text("reserve_cold_after", "Layer ID before the first eligible cold-side interface", "Schicht-ID vor der ersten geeigneten kaltseitigen Schichtgrenze").scope(DRYING_RESERVE_ENTRY),
    InputSpec::number("reserve_mc",''')
catalogue=change(catalogue,'''#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PeriodBasis''','''/// 🧱️ Applicability and first candidate for a model-derived drying reserve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReserveModelBasis {
    Unverified,
    Confirmed { roof: bool, cold_after: String },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PeriodBasis''')
catalogue=change(catalogue,'''    pub materials: Option<CondensateMaterials>,''','''    pub materials: Option<CondensateMaterials>,
    pub reserve_model: Option<ReserveModelBasis>,''')
catalogue=change(catalogue,'''        match case.entry_id.as_str() {
            SITE_ENTRY =>''','''        match case.entry_id.as_str() {
            DRYING_RESERVE_ENTRY if case.values.texts.get("reserve_method").is_some_and(|text| text == "model")
                && case.values.texts.get("reserve_element").is_some_and(|id| id == element_id) =>
            {
                let text = |key| case.values.texts.get(key).map(String::as_str).unwrap_or("");
                basis.reserve_model = Some(match (basis.reserve_model.is_none() && reserve_documented(&case.values), text("reserve_panel"), text("reserve_cold_after").trim()) {
                    (true, "roof" | "wall", layer) if !layer.is_empty() => ReserveModelBasis::Confirmed {
                        roof: text("reserve_panel") == "roof",
                        cold_after: layer.to_owned(),
                    },
                    _ => ReserveModelBasis::Unverified,
                });
            }
            SITE_ENTRY =>''')
catalogue=change(catalogue,'''fn drying_reserve_case(values: &CaseValues) -> (CheckStatus, LocalizedCopy) {
    let text = |key| values.texts.get(key).map(String::as_str).unwrap_or("");
    let documented = !text("reserve_element").trim().is_empty()
        && text("reserve_basis") == "confirmed"
        && !text("reserve_justification").trim().is_empty();
    if text("reserve_method") == "balance" {''','''fn reserve_documented(values: &CaseValues) -> bool {
    let text = |key| values.texts.get(key).map(String::as_str).unwrap_or("");
    !text("reserve_element").trim().is_empty() && text("reserve_basis") == "confirmed"
        && !text("reserve_justification").trim().is_empty()
}

fn drying_reserve_case(values: &CaseValues) -> (CheckStatus, LocalizedCopy) {
    let text = |key| values.texts.get(key).map(String::as_str).unwrap_or("");
    let documented = reserve_documented(values);
    if text("reserve_method") == "model" {
        return if documented && matches!(text("reserve_panel"), "roof" | "wall") && !text("reserve_cold_after").trim().is_empty() {
            (CheckStatus::Info, LocalizedCopy::new(
                "The linked envelope element reports the calculation from its current layer stack.",
                "Das verknüpfte Hüllbauteil zeigt die Berechnung aus seinem aktuellen Schichtenaufbau.",
            ))
        } else {
            (CheckStatus::UnverifiedBasis, LocalizedCopy::new(
                "Identify the envelope element, applicable closed timber panel and layer before the first eligible cold-side interface. Document the assessment basis.",
                "Hüllbauteil, zutreffende geschlossene Holztafel und Schicht vor der ersten geeigneten kaltseitigen Schichtgrenze angeben. Beurteilungsgrundlage nachweisen.",
            ))
        };
    }
    if text("reserve_method") == "balance" {''')
schema=change(schema,'["temperature", "airtight", "balance", "unconfirmed"]','["temperature", "airtight", "balance", "model", "unconfirmed"]')
schema=change(schema,'    "plane": {"type": "string"},','    "plane": {"type": "string"},\n    "coldAfter": {"type": "string", "minLength": 1},')

report=change(report,
'''    let drying = CheckResult::assess(
        format!("din4108-3.drying.{}", element.id), "DIN 4108-3:2024-03",
        ClauseId::new("DIN 4108-3", "5.2.2", "A.2.6"),
        subject, loc("Annex A drying capacity", "Verdunstungspotenzial nach Anhang A"),
    ).annex(AnnexChoice::De);''',
'''    let (drying_clause, drying_title) = if basis.reserve_model.is_some() {
        (ClauseId::new("DIN 4108-3", "5.2.3", "A.2.6"), loc("Drying reserve from layer stack", "Trocknungsreserve aus dem Schichtenaufbau"))
    } else {
        (ClauseId::new("DIN 4108-3", "5.2.2", "A.2.6"), loc("Annex A drying capacity", "Verdunstungspotenzial nach Anhang A"))
    };
    let drying = CheckResult::assess(
        format!("din4108-3.drying.{}", element.id), "DIN 4108-3:2024-03",
        drying_clause, subject, drying_title,
    ).annex(AnnexChoice::De);''')
report=change(report,'''    let Some(balance) = annex_a_period_balance(&element.layers, exposure) else {''','''    let Some((profile, balance)) = annex_a_winter_profile(&element.layers).and_then(|profile| {
        let balance = annex_a_period::period_balance_from_profile(&profile, exposure)?;
        Some((profile, balance))
    }) else {''')
report=change(report,'''    let drying = if mass <= 0.0 {''','''    let drying = if let Some(model) = basis.reserve_model {
        let evaluation = match model {
            catalogue::ReserveModelBasis::Confirmed { roof: recorded_roof, cold_after } if basis_confirmed && mass == 0.0 && recorded_roof == roof
                && element.layers.iter().all(|layer| layer.segments.is_empty()) =>
            {
                let mut candidates = element.layers.iter().enumerate().filter(|(_, layer)| layer.id == cold_after);
                match (candidates.next(), candidates.next()) {
                    (Some((index, _)), None) => annex_a_period::model_drying_reserve(&profile, index + 1, exposure),
                    _ => None,
                }
            }
            _ => None,
        };
        match evaluation {
            Some((index, gap, reserve)) => {
                let minimum = if roof { 0.250 } else { 0.100 };
                let from = &element.layers[index - 1].id;
                let to = &element.layers[index].id;
                let status = if reserve >= minimum { CheckStatus::Pass } else { CheckStatus::Fail };
                drying.utilization(Quantity::new(QuantityKind::Mass, minimum), Quantity::new(QuantityKind::Mass, reserve))
                    .status(status).explanation(loc(
                        &format!("The cold-side interface {from} → {to} has the smallest vapour-pressure gap ({gap:.1} Pa). Annual reserve {reserve:.3} kg/m²; minimum {minimum:.3} kg/m²."),
                        &format!("Die kaltseitige Schichtgrenze {from} → {to} hat die kleinste Dampfdruckdifferenz ({gap:.1} Pa). Jährliche Reserve {reserve:.3} kg/m²; Mindestwert {minimum:.3} kg/m²."),
                    ))
            }
            None => drying.status(CheckStatus::UnverifiedBasis).explanation(loc(
                "This calculation requires a confirmed homogeneous stack and exposure, a condensation-free winter period and one identifiable cold-side interface with the smallest pressure gap.",
                "Diese Berechnung erfordert einen bestätigten homogenen Aufbau und bestätigte Randbedingungen, eine tauwasserfreie Tauperiode und eine eindeutig bestimmbare kaltseitige Schichtgrenze mit der kleinsten Dampfdruckdifferenz.",
            )),
        }
    } else if mass <= 0.0 {''')

after=[s.encode() for s in (annex,catalogue,schema,report)]
assert all(a!=b for a,b in zip(after,before))
assert all(len(str(p.resolve()).encode("utf-16-le"))//2<=256 for p in paths)
json.loads(schema)
if "--apply" not in sys.argv:
    for p,b in zip(paths,after): print(sha256(b).hexdigest(),p)
    sys.exit(0)

archive=Path.home()/".local/share/semio/source-recovery/norm-din4108-drying-plane-preimages-2026-12-13-0130.tgz"
with archive.open("xb") as stream:
    os.fchmod(stream.fileno(),0o600)
    with tarfile.open(fileobj=stream,mode="w:gz") as packed:
        for path,body in zip(paths,before):
            entry=tarfile.TarInfo(str(path))
            entry.mode=0o600
            entry.size=len(body)
            packed.addfile(entry,BytesIO(body))
with tarfile.open(archive,mode="r:gz") as packed:
    assert all(packed.extractfile(str(path)).read()==body for path,body in zip(paths,before))
assert all(p.read_bytes()==b for p,b in zip(paths,before))
scratch=Path(__file__).parent/"🗑️generated"
for p,old,new in zip(paths,before,after):
    with tempfile.NamedTemporaryFile(dir=scratch,delete=False) as t:
        t.write(new)
        stage=Path(t.name)
    try:
        stage.chmod(p.stat().st_mode&0o777)
        assert p.read_bytes()==old
        os.replace(stage,p)
    finally:
        stage.unlink(missing_ok=True)
assert all(p.read_bytes()==b for p,b in zip(paths,after))
print("Verified exact before-images",archive.name,sha256(archive.read_bytes()).hexdigest())
