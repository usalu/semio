from pathlib import Path
import io,os,sys,tarfile
w=Path("✏️s/🔌️plugins/📕️norm"); s=next(w.glob("🗿️artifacts/*din4108/**/✳️any")); c=s/"🧬️schema/💡️inferences/⚖️checks/💧️part-3-moisture"
cat=c/"📇️catalogue/🦀️.rs"; calc=c/"📊️annex-a-period/🦀️.rs"; report=c/"🦀️.rs"
a={p:p.read_bytes() for p in (cat,calc,report)}
def replace(t,old,new):
    assert t.count(old)==1,old
    return t.replace(old,new)
t=a[cat].decode()
t=replace(t,'Layer ID before the first eligible cold-side interface", "Schicht-ID vor der ersten geeigneten kaltseitigen Schichtgrenze','Condensation-free only: layer ID before the first eligible cold-side interface", "Nur ohne Tauwasserausfall: Schicht-ID vor der ersten geeigneten kaltseitigen Schichtgrenze')
t=replace(t,'(true, "roof" | "wall", layer) if !layer.is_empty() => ReserveModelBasis::Confirmed {','(true, "roof" | "wall", layer) => ReserveModelBasis::Confirmed {')
t=replace(t,'if documented && matches!(text("reserve_panel"), "roof" | "wall") && !text("reserve_cold_after").trim().is_empty() {','if documented && matches!(text("reserve_panel"), "roof" | "wall") {')
t=replace(t,'The linked envelope element reports the calculation from its current layer stack.','The linked envelope element uses its layer stack. If the stack remains condensation-free, identify the layer before the first eligible cold-side interface.')
t=replace(t,'Das verknüpfte Hüllbauteil zeigt die Berechnung aus seinem aktuellen Schichtenaufbau.','Das verknüpfte Hüllbauteil verwendet seinen Schichtenaufbau. Bleibt der Aufbau tauwasserfrei, die Schicht vor der ersten geeigneten kaltseitigen Schichtgrenze angeben.')
t=replace(t,'Identify the envelope element, applicable closed timber panel and layer before the first eligible cold-side interface. Document the assessment basis.','Identify the envelope element and applicable closed timber panel. Document the assessment basis.')
t=replace(t,'Hüllbauteil, zutreffende geschlossene Holztafel und Schicht vor der ersten geeigneten kaltseitigen Schichtgrenze angeben. Beurteilungsgrundlage nachweisen.','Hüllbauteil und zutreffende geschlossene Holztafel angeben. Beurteilungsgrundlage nachweisen.')
annex=replace(a[calc].decode(),'/// 🧮️ Finds the unique minimum pressure gap at an eligible internal cold-side interface.', '''/// 💧️ Potential annual reserve on the single interface on which winter condensation occurs.
pub(super) fn model_drying_reserve_for_condensation(balance: &AnnexAPeriodBalance) -> Option<(usize, f64)> {
    let [plane] = balance.planes.as_slice() else { return None };
    let mass = balance.condensed_kg_m2;
    let capacity = balance.evaporation_capacity_kg_m2;
    if plane.interface_index == 0 || !mass.is_finite() || mass <= 0.0 || mass != plane.condensed_kg_m2
        || !capacity.is_finite() || capacity < 0.0
    {
        return None;
    }
    Some((plane.interface_index, capacity - mass))
}

/// 🧮️ Finds the unique minimum pressure gap at an eligible internal cold-side interface.''')
old=a[report].decode()
begin=old.index('        let evaluation = match model {')
end=old.index('    } else if mass <= 0.0 {',begin)
new=old[:begin]+'''        let evaluation = match model {
            catalogue::ReserveModelBasis::Confirmed { roof: recorded_roof, cold_after }
                if basis_confirmed && recorded_roof == roof && element.layers.iter().all(|layer| layer.segments.is_empty()) =>
            {
                if mass > 0.0 {
                    annex_a_period::model_drying_reserve_for_condensation(&balance).map(|(index, reserve)| (index, None, reserve))
                } else {
                    let mut candidates = element.layers.iter().enumerate().filter(|(_, layer)| layer.id == cold_after);
                    match (candidates.next(), candidates.next()) {
                        (Some((index, _)), None) if !cold_after.is_empty() => annex_a_period::model_drying_reserve(&profile, index + 1, exposure)
                            .map(|(index, gap, reserve)| (index, Some(gap), reserve)),
                        _ => None,
                    }
                }
            }
            _ => None,
        };
        match evaluation {
            Some((index, gap, reserve)) => {
                let minimum = if roof { 0.250 } else { 0.100 };
                let from = &element.layers[index - 1].id;
                let to = &element.layers[index].id;
                let (en, de) = if let Some(gap) = gap {
                    (
                        format!("The cold-side interface {from} → {to} has the smallest vapour-pressure gap ({gap:.1} Pa). Annual reserve {reserve:.3} kg/m² against a minimum of {minimum:.3} kg/m²."),
                        format!("Die kaltseitige Schichtgrenze {from} → {to} hat die kleinste Dampfdruckdifferenz ({gap:.1} Pa). Jährliche Reserve {reserve:.3} kg/m² bei einem Mindestwert von {minimum:.3} kg/m²."),
                    )
                } else {
                    (
                        format!("Winter condensate {mass:.3} kg/m² occurs at {from} → {to}. From potential evaporation of {capacity:.3} kg/m², the annual reserve is {reserve:.3} kg/m² against a minimum of {minimum:.3} kg/m²."),
                        format!("An der Schichtgrenze {from} → {to} fallen {mass:.3} kg/m² Wintertauwasser an. Aus {capacity:.3} kg/m² Verdunstungspotenzial ergibt sich eine jährliche Reserve von {reserve:.3} kg/m² bei einem Mindestwert von {minimum:.3} kg/m²."),
                    )
                };
                drying.minimum(Quantity::new(QuantityKind::MassPerArea, reserve), Quantity::new(QuantityKind::MassPerArea, minimum))
                    .status(if reserve >= minimum { CheckStatus::Pass } else { CheckStatus::Fail })
                    .explanation(loc(&en, &de))
            }
            None => drying.status(CheckStatus::UnverifiedBasis).explanation(loc(
                "Confirm the homogeneous stack and exposure. Use a single calculated condensation interface, or identify the cold-side candidate interfaces for a condensation-free winter.",
                "Homogenen Aufbau und Randbedingungen bestätigen. Eine einzelne berechnete Tauwasserebene verwenden oder für einen tauwasserfreien Winter die kaltseitigen Schichtgrenzen bestimmen.",
            )),
        }
'''+old[end:]
after={cat:t.encode(),calc:annex.encode(),report:new.encode()}
gd=Path(sys.argv[1])
with tarfile.open(gd/"din4108-single-wet-preimages.tgz","x:gz") as archive:
    for i,(p,data) in enumerate(a.items()):
        member=tarfile.TarInfo(f"{i}/{p.name}"); member.size=len(data); archive.addfile(member,io.BytesIO(data))
for i,(p,data) in enumerate(after.items()):
    tmp=gd/f"din4108-wet-{i}.pending"
    with tmp.open("xb") as f: f.write(data)
    tmp.chmod(p.stat().st_mode & 0o777)
assert all(p.read_bytes()==data for p,data in a.items())
for i,p in enumerate(after):
    assert p.read_bytes()==a[p]
    os.replace(gd/f"din4108-wet-{i}.pending",p)
assert all(p.read_bytes()==data for p,data in after.items())
print("Applied single-actual-wet-interface drying reserve with signed evaporation minus winter condensate")
