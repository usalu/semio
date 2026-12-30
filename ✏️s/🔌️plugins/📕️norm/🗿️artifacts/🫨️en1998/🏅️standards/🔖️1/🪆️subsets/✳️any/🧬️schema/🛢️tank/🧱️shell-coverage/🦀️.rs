//! 🛢️ Evidence and coverage of the shell courses of one steel tank.

use crate::tank_shell::Shell;
use std::collections::BTreeSet;

/// 🚦️ A pass requires the entire applicable evidence set; an observed failure remains a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict { Pass, Fail, Unverified }

/// 📍️ One documented constant-thickness wall course and its matched seismic demands.
pub struct Section<'a> {
    pub id: &'a str,
    pub bottom_m: f64,
    pub top_m: f64,
    pub source: &'a str,
    pub radius_m: f64,
    pub thickness_m: f64,
    pub modulus_pa: f64,
    pub yield_pa: f64,
    pub min_pressure_pa: f64,
    pub max_pressure_pa: f64,
    pub quality: &'a str,
    pub elastic_demand_pa: f64,
    pub plastic_demand_pa: f64,
    pub elastic_coverage_source: &'a str,
}

/// 📋️ A tank's declared complete wall-course roster and its identification evidence.
pub struct Roster<'a> {
    pub tank_id: &'a str,
    pub height_m: f64,
    pub roster_source: &'a str,
    pub sections: &'a [Section<'a>],
}

/// 🧮️ A section result and the two separate capacities in pascals.
#[derive(Clone, Debug)]
pub struct SectionResult<'a> {
    pub id: &'a str,
    pub elastic: Verdict,
    pub plastic: Verdict,
    pub elastic_demand_pa: f64,
    pub plastic_demand_pa: f64,
    pub elastic_limit_pa: Option<f64>,
    pub plastic_limit_pa: Option<f64>,
}

/// 📊️ Independent whole-shell decisions, retaining the underlying section results.
pub struct Coverage<'a> {
    pub complete: bool,
    pub elastic: Verdict,
    pub plastic: Verdict,
    pub governing_assessed_elastic: Option<&'a str>,
    pub governing_assessed_plastic: Option<&'a str>,
    pub sections: Vec<SectionResult<'a>>,
}

/// ⚖️ Compares one demand with its limit; a demand of 0 is no verdict, because a wall under its own weight and an earthquake is always compressed.
fn compare(demand: f64, limit: Option<f64>) -> Verdict {
    match limit.filter(|_| demand.is_finite() && demand > 0.0) {
        Some(value) if demand <= value => Verdict::Pass,
        Some(_) => Verdict::Fail,
        None => Verdict::Unverified,
    }
}

/// 🔍️ Checks each course using the shared section kernel and separately aggregates the two modes.
pub fn assess<'a>(roster: &Roster<'a>) -> Coverage<'a> {
    let mut ids = BTreeSet::new();
    let mut ordered: Vec<_> = roster.sections.iter().collect();
    ordered.sort_by(|a, b| a.bottom_m.total_cmp(&b.bottom_m).then(a.top_m.total_cmp(&b.top_m)).then(a.id.cmp(b.id)));
    let mut end = 0.0;
    let mut complete = !roster.tank_id.trim().is_empty() && !roster.roster_source.trim().is_empty() && roster.height_m.is_finite() && roster.height_m > 0.0 && !ordered.is_empty();
    for section in &ordered {
        if section.id.trim().is_empty() || !ids.insert(section.id) || !section.bottom_m.is_finite() || !section.top_m.is_finite() || section.bottom_m != end || section.top_m <= section.bottom_m {
            complete = false;
        }
        end = section.top_m;
    }
    complete &= end == roster.height_m;
    let sections = roster.sections.iter().map(|section| {
        let pressures = section.min_pressure_pa.is_finite() && section.max_pressure_pa.is_finite() && section.min_pressure_pa >= 0.0 && section.min_pressure_pa <= section.max_pressure_pa;
        let shell = if pressures && !section.source.trim().is_empty() { Shell::new(section.radius_m, section.thickness_m, section.modulus_pa, section.yield_pa) } else { None };
        let elastic_limit_pa = shell.as_ref().and_then(|shell| shell.elastic_limit(section.min_pressure_pa, section.quality));
        let plastic_limit_pa = shell.as_ref().and_then(|shell| shell.plastic_limit(section.max_pressure_pa));
        SectionResult { id: section.id, elastic: compare(section.elastic_demand_pa, elastic_limit_pa), plastic: compare(section.plastic_demand_pa, plastic_limit_pa), elastic_demand_pa: section.elastic_demand_pa, plastic_demand_pa: section.plastic_demand_pa, elastic_limit_pa, plastic_limit_pa }
    }).collect::<Vec<_>>();
    let aggregate = |verdicts: Vec<Verdict>, covered: bool| {
        if verdicts.contains(&Verdict::Fail) { Verdict::Fail }
        else if covered && verdicts.iter().all(|value| *value == Verdict::Pass) { Verdict::Pass }
        else { Verdict::Unverified }
    };
    let elastic = aggregate(sections.iter().map(|row| row.elastic).collect(), complete && roster.sections.iter().all(|section| !section.elastic_coverage_source.trim().is_empty()));
    let plastic = aggregate(sections.iter().map(|row| row.plastic).collect(), complete);
    let governing = |plastic: bool| sections.iter().filter_map(|row| {
        let (verdict, demand, limit) = if plastic { (row.plastic, row.plastic_demand_pa, row.plastic_limit_pa) } else { (row.elastic, row.elastic_demand_pa, row.elastic_limit_pa) };
        let limit = limit?;
        if verdict == Verdict::Unverified { return None; }
        let utilization = if limit == 0.0 { if demand == 0.0 { 0.0 } else { f64::INFINITY } } else { demand / limit };
        Some((row.id, utilization))
    }).max_by(|a, b| a.1.total_cmp(&b.1)).map(|row| row.0);
    let governing_assessed_elastic = governing(false);
    let governing_assessed_plastic = governing(true);
    Coverage { complete, elastic, plastic, governing_assessed_elastic, governing_assessed_plastic, sections }
}
