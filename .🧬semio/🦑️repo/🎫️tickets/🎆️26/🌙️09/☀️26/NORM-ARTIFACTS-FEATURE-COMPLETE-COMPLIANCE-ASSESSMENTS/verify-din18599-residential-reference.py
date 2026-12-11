"""🏡 Cross-check the DIN V 18599 residential reference routes with Rust and SQLite."""
import csv
import os
from pathlib import Path
import re
import sqlite3
import subprocess

ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
artifact = workspace / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any"
checks = artifact / "🧬️schema/💡️inferences/⚖️checks"
balance = (checks / "🧮️balance-model/🦀️.rs").read_text(encoding="utf-8")
derived = (checks / "🔥️derived-balance/🦀️.rs").read_text(encoding="utf-8")
tables = (checks / "📜️norm-tables/🦀️.rs").read_text(encoding="utf-8")
fixtures = artifact / "🧬️schema/🧪️tests/⚖️compliance/🧫️fixtures"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
runner = generated / "din18599-residential-reference.rs"
binary = runner.with_suffix(".exe")


def definition(source, name):
    return re.search(rf"^(?:pub(?:\(super\))? )?(?:fn|struct) {name}\b.*?^\}}", source, re.M | re.S)[0].removeprefix("pub(super) ")


constants = re.findall(r"^pub const (?:DIN_V_18599_1_RHO_CA|DIN_V_18599_2_INFILTRATION_N_INF|GEG_ANLAGE1_REFERENCE_OUTDOOR_AIR_CHANGE_1_H): f64 = [^;]+;", tables, re.M)
assert len(constants) == 3
runner.write_text("\n".join([
    "#![allow(dead_code)]",
    *constants,
    *(definition(balance, name) for name in ("heat_recovery_efficiency", "residential_reference_ventilation_hv", "RenewableElectricityMonth", "BalanceDerived")),
    *(definition(derived, name) for name in ("monthly_renewable_electricity_credit_kwh", "balance_for")),
    r"""
use std::io::{self, BufRead};
const RHO_CA: f64 = DIN_V_18599_1_RHO_CA;
const DIN_V_18599_1_DAYS_PER_MONTH: [f64; 12] = [31.,28.,31.,30.,31.,30.,31.,31.,30.,31.,30.,31.];
pub enum PvGenerationBasis { NoPv }
#[derive(Clone, Copy, PartialEq)] enum BuildingCategory { Residential, NonResidential }
#[derive(Clone, Copy)] enum AutomationClass { A, C }
struct Dhw { specific_demand_kwh_person_a: f64, storage_loss_kwh_a: f64, distribution_loss_kwh_a: f64, energy_carrier: String }
struct Cooling(bool);
impl Cooling {
    fn is_installed(&self) -> bool { self.0 }
    fn eer(&self) -> f64 { 2.5 }
    fn energy_carrier(&self) -> &str { "electricity" }
}
struct Ventilation { fan_power_w: f64 }
struct Din18599Snapshot { building_category: BuildingCategory, heated_volume_m3: f64, dhw: Dhw, automation_class: AutomationClass, cooling: Cooling, ventilation: Ventilation }
struct EnvelopeElement;
#[derive(Clone, Copy)] struct Month { q_h_kwh: f64, q_c_kwh: f64 }
struct ZoneBalance { h_t: f64, h_v: f64, q_h_nd_kwh: f64, q_c_nd_kwh: f64, q_l_kwh: f64, months: [Month; 12] }
fn heat_transferring_envelope_area(_: &[EnvelopeElement]) -> f64 { 100.0 }
fn residential_dhw_profile_kwh_a(_: &Din18599Snapshot) -> Option<f64> { Some(600.0) }
fn occupants(_: &Din18599Snapshot) -> usize { 1 }
fn fan_operating_hours_weighted(_: &Din18599Snapshot) -> f64 { 5000.0 }
fn automation_factor(class: AutomationClass) -> f64 {
    match class { AutomationClass::A => 0.88, AutomationClass::C => 0.97 }
}
fn uses_grid_electricity(carrier: &str) -> bool { carrier == "electricity" }
fn primary_energy_factor(carrier: &str) -> f64 { if uses_grid_electricity(carrier) { 1.8 } else { 1.1 } }
fn main() {
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let row: Vec<_> = line.split('\t').collect();
        if let ["ventilation", net, gross, eta] = row.as_slice() {
            let hv = residential_reference_ventilation_hv(net.parse().unwrap(), gross.parse().unwrap());
            let status = if heat_recovery_efficiency(eta.parse().unwrap()).is_some() { "info" } else { "unverified" };
            println!("{hv:.8}\t{status}");
        } else if let ["services", reference, automation, dhw, cooling] = row.as_slice() {
            let doc = Din18599Snapshot {
                building_category: BuildingCategory::Residential,
                heated_volume_m3: 300.0,
                dhw: Dhw { specific_demand_kwh_person_a: 0.0, storage_loss_kwh_a: 100.0, distribution_loss_kwh_a: 100.0, energy_carrier: (*dhw).to_owned() },
                automation_class: if *automation == "A" { AutomationClass::A } else { AutomationClass::C },
                cooling: Cooling(*cooling == "1"),
                ventilation: Ventilation { fan_power_w: 0.0 },
            };
            let zone = ZoneBalance { h_t: 0.0, h_v: 0.0, q_h_nd_kwh: 1000.0, q_c_nd_kwh: 500.0, q_l_kwh: 0.0, months: [Month { q_h_kwh: 0.0, q_c_kwh: 0.0 }; 12] };
            let result = balance_for(&doc, &[], vec![zone], 1.0, "natural_gas", (PvGenerationBasis::NoPv, [0.0; 12]), *reference == "1");
            println!("{:.8}", result.q_p_kwh);
        }
    }
}
""",
]), encoding="utf-8")
rust = os.getenv("DIN_WITNESS_RUSTC")
command = [rust] if rust else ["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc"]
subprocess.run([*command, "--edition", "2024", str(runner), "-o", str(binary)], check=True, cwd=workspace)

with (fixtures / "residential-reference-ventilation.tsv").open(encoding="utf-8") as file:
    ventilation = list(csv.reader(file, delimiter="\t"))[1:]
with (fixtures / "residential-reference-services.tsv").open(encoding="utf-8") as file:
    services = list(csv.reader(file, delimiter="\t"))[1:]
requests = [["ventilation", *row[1:4]] for row in ventilation] + [["services", *row[1:5]] for row in services]
output = subprocess.check_output([binary], text=True, input="".join("\t".join(row) + "\n" for row in requests)).splitlines()
assert len(output) == len(requests)
with sqlite3.connect(":memory:") as db:
    for case, actual in zip(ventilation, output):
        name, net, gross, eta, expected, status = case
        hv, verdict = db.execute("""
            SELECT 0.34 * (0.50 * ? + 0.20 * ?),
              CASE WHEN ? BETWEEN 0.0 AND 1.0 THEN 'info' ELSE 'unverified' END
        """, (float(net), float(gross), float(eta))).fetchone()
        observed, observed_status = actual.split("\t")
        assert abs(float(observed) - hv) < 1e-8 and abs(hv - float(expected)) < 1e-8, name
        assert verdict == status == observed_status, name
    for case, actual in zip(services, output[len(ventilation):]):
        name, reference, automation, fuel, cooling, expected = case
        (value,) = db.execute("""
            WITH profile(reference, automation, fuel, cooling) AS (VALUES (?, ?, ?, ?))
            SELECT CASE WHEN reference = 1 THEN (1000.0 + 800.0) * 1.1 * 0.97
                ELSE (1000.0 * 1.1 + 800.0 * CASE fuel WHEN 'electricity' THEN 1.8 ELSE 1.1 END
                      + cooling * 500.0 / 2.5 * 1.8) * CASE automation WHEN 'A' THEN 0.88 ELSE 0.97 END END
            FROM profile
        """, (int(reference), automation, fuel, int(cooling))).fetchone()
        assert abs(float(actual) - value) < 1e-8 and abs(value - float(expected)) < 1e-8, name
print(f"Rust and SQLite agree on {len(ventilation)} ventilation and {len(services)} primary energy cases.")
