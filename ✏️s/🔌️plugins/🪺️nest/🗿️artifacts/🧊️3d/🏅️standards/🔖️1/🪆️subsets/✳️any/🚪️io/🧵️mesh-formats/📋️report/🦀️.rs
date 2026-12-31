//! 📋️ Packing report: fill, mass and balance per used container, as JSON or localised text.

use super::{CodecError, Locale, PlacedItem};
use std::fmt::Write;

/// 🗃️ A container copy the layout may use; `volume` in mm³.
pub struct ContainerUse {
    pub container_id: String,
    pub copy: u32,
    pub volume: f64,
    pub used_height: f64,
    pub max_mass: Option<f64>,
}

/// 🕳️ A part copy that found no place.
#[derive(Clone, Debug, PartialEq)]
pub struct Unplaced {
    pub part_id: String,
    pub copy: u32,
}

/// 🧮️ Totals of one container copy.
#[derive(Clone, Debug, PartialEq)]
pub struct ContainerReport {
    pub container_id: String,
    pub copy: u32,
    pub items: usize,
    pub mass: f64,
    pub overweight: bool,
    pub fill_ratio: f64,
    pub used_height: f64,
    pub centre_of_mass: Option<[f64; 3]>,
}

/// 📦️ The packed and target volumes in cubic millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubsetVolume {
    pub packed: f64,
    pub target: f64,
}

/// 📋️ The whole packing result, containers in caller order.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub containers: Vec<ContainerReport>,
    pub placed: usize,
    pub total_mass: f64,
    pub unplaced: Vec<Unplaced>,
    pub subset_volume: Option<SubsetVolume>,
}

/// 🧾️ Aggregates items into their containers.
pub fn packing_report(items: &[PlacedItem], containers: &[ContainerUse], unplaced: &[Unplaced]) -> Result<Report, CodecError> {
    let check = |v: f64, at: usize| match v {
        v if !v.is_finite() => Err(CodecError::NonFinite { at }),
        v if v < 0.0 => Err(CodecError::Negative { at }),
        v => Ok(v),
    };
    let mut sums = vec![(0usize, 0.0, 0.0, [0.0; 3]); containers.len()];
    let index: std::collections::HashMap<(&str, u32), usize> = containers.iter().enumerate().map(|(i, c)| ((c.container_id.as_str(), c.copy), i)).collect();
    for (at, item) in items.iter().enumerate() {
        let slot = *index.get(&(item.container_id.as_str(), item.container_copy)).ok_or(CodecError::UnknownContainer { at })?;
        let sum = &mut sums[slot];
        let mass = check(item.mass, at)?;
        sum.0 += 1;
        sum.1 += mass;
        sum.2 += check(item.volume, at)?;
        let centre = item.pose.apply(item.centre_of_mass)?;
        for k in 0..3 {
            sum.3[k] += mass * centre[k];
        }
    }
    let mut out = Report { containers: Vec::new(), placed: items.len(), total_mass: 0.0, unplaced: unplaced.to_vec(), subset_volume: None };
    for (at, (c, (count, mass, volume, moment))) in containers.iter().zip(sums).enumerate() {
        check(c.used_height, at)?;
        if check(c.volume, at)? == 0.0 || c.max_mass.is_some_and(|m| !m.is_finite()) {
            return Err(CodecError::NonFinite { at });
        }
        if count == 0 {
            continue;
        }
        let fill_ratio = check(volume / c.volume, at)?;
        let centre_of_mass = (mass > 0.0).then(|| moment.map(|m| m / mass));
        if centre_of_mass.iter().flatten().any(|v| !v.is_finite()) {
            return Err(CodecError::NonFinite { at });
        }
        out.total_mass = check(out.total_mass + mass, at)?;
        out.containers.push(ContainerReport {
            container_id: c.container_id.clone(),
            copy: c.copy,
            items: count,
            mass,
            overweight: c.max_mass.is_some_and(|max| mass > max),
            fill_ratio,
            used_height: c.used_height,
            centre_of_mass,
        });
    }
    Ok(out)
}

fn string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 🔣️ Language-neutral camelCase JSON.
pub fn report_json(report: &Report) -> String {
    let containers: Vec<String> = report
        .containers
        .iter()
        .map(|c| {
            let centre = c.centre_of_mass.map_or("null".into(), |[x, y, z]| format!("[{x},{y},{z}]"));
            format!(
                "{{\"containerId\":{},\"copy\":{},\"items\":{},\"mass\":{},\"overweight\":{},\"fillRatio\":{},\"usedHeight\":{},\"centreOfMass\":{centre}}}",
                string(&c.container_id), c.copy, c.items, c.mass, c.overweight, c.fill_ratio, c.used_height
            )
        })
        .collect();
    let unplaced: Vec<String> = report.unplaced.iter().map(|u| format!("{{\"partId\":{},\"copy\":{}}}", string(&u.part_id), u.copy)).collect();
    let subset = report.subset_volume.map_or(String::new(), |v| format!(",\"subsetVolume\":{{\"packed\":{},\"target\":{}}}", v.packed, v.target));
    format!("{{\"placed\":{},\"totalMass\":{},\"containers\":[{}],\"unplaced\":[{}]{subset}}}", report.placed, report.total_mass, containers.join(","), unplaced.join(","))
}

/// 🗣️ Readable report; copies are counted from 1 and German uses a decimal comma.
pub fn report_text(report: &Report, locale: Locale) -> String {
    let de = locale == Locale::De;
    let t = |en: &'static str, german: &'static str| if de { german } else { en };
    let n = |v: f64, digits: usize| {
        let s = format!("{v:.digits$}");
        if de {
            s.replace('.', ",")
        } else {
            s
        }
    };
    let mut out = format!(
        "{}\n{}: {}\n{}: {}\n{}: {} kg\n",
        t("Packing report", "Packbericht"),
        t("Placed items", "Platzierte Teile"),
        report.placed,
        t("Unplaced items", "Nicht platzierte Teile"),
        report.unplaced.len(),
        t("Total mass", "Gesamtmasse"),
        n(report.total_mass, 3)
    );
    if let Some(volume) = report.subset_volume {
        let _ = writeln!(out, "{}: {} / {} mm³", t("Packed volume / target", "Packvolumen / Ziel"), n(volume.packed, 2), n(volume.target, 2));
    }
    for c in &report.containers {
        let _ = write!(
            out,
            "\n{} {} #{}\n  {}: {}\n  {}: {} %\n  {}: {} mm\n  {}: {} kg{}\n",
            t("Container", "Behälter"),
            c.container_id,
            u64::from(c.copy) + 1,
            t("Items", "Teile"),
            c.items,
            t("Fill rate", "Füllgrad"),
            n(c.fill_ratio * 100.0, 1),
            t("Used height", "Genutzte Höhe"),
            n(c.used_height, 1),
            t("Mass", "Masse"),
            n(c.mass, 3),
            if c.overweight { t(" (exceeds limit)", " (über dem Grenzwert)") } else { "" }
        );
        if let Some([x, y, z]) = c.centre_of_mass {
            let _ = writeln!(out, "  {}: x {}, y {}, z {} mm", t("Centre of mass", "Schwerpunkt"), n(x, 1), n(y, 1), n(z, 1));
        }
    }
    if !report.unplaced.is_empty() {
        let _ = writeln!(out, "\n{}:", t("Unplaced items", "Nicht platzierte Teile"));
        for u in &report.unplaced {
            let _ = writeln!(out, "  {} #{}", u.part_id, u64::from(u.copy) + 1);
        }
    }
    out
}
