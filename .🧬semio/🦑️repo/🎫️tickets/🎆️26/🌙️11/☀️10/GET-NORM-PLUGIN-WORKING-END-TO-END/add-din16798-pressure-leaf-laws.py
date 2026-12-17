from pathlib import Path
import io,json,tarfile
r=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798');p=next(r.rglob('🧬️mutations/🧪️tests/🔬️unit/🦀️.rs'));data=p.read_bytes();stamp=p.stat().st_mtime_ns;s=data.decode();assert 'fn pressure_evidence_set_clear_and_inverse()' not in s
test='''
#[test]
fn pressure_evidence_set_clear_and_inverse() {
    use semio_s_artifact_norm_din16798_model::{EnvelopePressureTestEvidence, SiteWindEvidence, SteadyPressureEvidence};
    let base = Din16798Snapshot::default();
    let pressure = EnvelopePressureTestEvidence { permeability_m3_h_m2: 2.5, reference_area_m2: 300.0, reference_pressure_pa: 50.0, pressure_exponent: 0.65, test_reference: "test".into() };
    let wind = SiteWindEvidence { reference_wind_speed_mps: 4.0, site_roughness_factor: 0.8, site_topography_factor: 1.0, meteorological_roughness_factor: 1.0, meteorological_topography_factor: 1.0, weather_reference: "weather".into(), exposure_reference: "site".into() };
    let steady = SteadyPressureEvidence { zone_id: base.zones[0].id.clone(), reference_temperature_k: 293.15, reference_density_kg_m3: 1.2, outside_temperature_k: 278.15, inside_temperature_k: 293.15, supply_kg_h: 200.0, extract_kg_h: 180.0, paths: vec![], condition_reference: "condition".into(), site_wind_weather_reference: "weather".into() };
    let cases = [
        ("pressure", Din16798Mutation::ChangeEnvelopePressureTest(ChangeEnvelopePressureTest { value: Some(pressure) }), Din16798Mutation::ChangeEnvelopePressureTest(ChangeEnvelopePressureTest { value: None })),
        ("wind", Din16798Mutation::ChangeSiteWind(ChangeSiteWind { value: Some(wind) }), Din16798Mutation::ChangeSiteWind(ChangeSiteWind { value: None })),
        ("steady", Din16798Mutation::ChangeSteadyPressure(ChangeSteadyPressure { value: Some(steady) }), Din16798Mutation::ChangeSteadyPressure(ChangeSteadyPressure { value: None })),
    ];
    for (name, set, clear) in cases {
        assert_mutates_and_restores(name, &base, set.clone());
        let populated = apply(&set, &base);
        assert_mutates_and_restores(name, &populated, clear.clone());
        assert_eq!(apply(&clear, &populated), base);
    }
}
'''
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-pressure-leaf-laws-pre-recovery-20261213T2143Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    info=tarfile.TarInfo(str(p));info.size=len(data);info.mtime=p.stat().st_mtime;dest.addfile(info,io.BytesIO(data))
assert p.read_bytes()==data and p.stat().st_mtime_ns==stamp;p.write_text(s+test)
print('added pressure set, clear and inverse law',backup)
