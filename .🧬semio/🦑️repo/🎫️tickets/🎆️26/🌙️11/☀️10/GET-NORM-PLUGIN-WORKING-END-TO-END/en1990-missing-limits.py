import sys,json,re
from pathlib import Path
R=Path(sys.argv[1]);I=R/"🧬️schema/💡️inferences";out={}
def ed(p,*prs):
    s=out.get(p) or p.read_text()
    for o,n in prs:
        assert s.count(o)==1,(s.count(o),o[:80]); s=s.replace(o,n)
    out[p]=s
S=I/"📏️serviceability-and-fatigue/🦀️.rs"
ed(S,('''    if ratio <= 0.0 {
        report.push(not_applicable(id, "EN 1990 Annex A1.4"''','''    if ratio <= 0.0 && value != 0.0 {
        let limit_field = if key == "deflection-w3" { "deflectionLimitRatioW3" } else { "deflectionLimitRatio" };
        report.push(missing_input(id, "EN 1990 Annex A1.4", clause, copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, vec![(member_subject(member, limit_field), copy("Enter the deflection limit L/n.", "Die Durchbiegungsgrenze L/n eintragen."))], copy(format!("The deflection of {:.1} mm is not verified, because no limit L/n is entered.", value * 1000.0), format!("Die Durchbiegung von {:.1} mm ist nicht nachgewiesen, weil keine Grenze L/n eingetragen ist.", value * 1000.0))));
        return;
    }
    if ratio <= 0.0 {
        report.push(not_applicable(id, "EN 1990 Annex A1.4"'''),
('''    if member.vibration_frequency_min <= 0.0 {
''','''    if member.vibration_frequency_min <= 0.0 && member.vibration_frequency != 0.0 {
        report.push(missing_input(id, "EN 1990 Annex A1.4", clause, copy("Vibration frequency", "Schwingungsfrequenz"), document.annex, CheckStatus::UnverifiedBasis, vec![(member_subject(member, "vibrationFrequencyMin"), copy("Enter the minimum frequency.", "Die Mindestfrequenz eintragen."))], copy(format!("The frequency of {:.2} Hz is not verified, because no minimum frequency is entered.", member.vibration_frequency), format!("Die Frequenz von {:.2} Hz ist nicht nachgewiesen, weil keine Mindestfrequenz eingetragen ist.", member.vibration_frequency))));
        return;
    }
    if member.vibration_frequency_min <= 0.0 {
'''))
ed(R/"🔮️oracles/🚦️check-outcome/🐍️.py",('''                rows[f"en1990.a14.{key}.{mid}"] = "fail" if value != 0 else "unverifiedBasis"
        absent''','''                rows[f"en1990.a14.{key}.{mid}"] = "fail" if value != 0 else "unverifiedBasis"
            elif m[ratio] <= 0 and value != 0:
                rows[f"en1990.a14.{key}.{mid}"] = "unverifiedBasis"
        if m["vibrationFrequencyMin"] <= 0 and m["vibrationFrequency"] != 0:
            rows[f"en1990.a14.vibration.{mid}"] = "unverifiedBasis"
        absent'''))
J=R/"🧪️tests/🧫️fixtures/🚦️check-outcome/missing-inputs-rail/🔣️.json"; raw=J.read_text(); d=json.loads(raw); m=d["members"][0]; print({k:m[k] for k in m if "eflection" in k or "ibration" in k},m["id"])
for k,v in {"deflectionW3":0.005,"deflectionLimitRatio":0.0,"deflectionLimitRatioW3":0.0,"vibrationFrequency":5.5,"vibrationFrequencyMin":0.0}.items(): m[k]=v
i=re.search(r'\n(\s+)"',raw); out[J]=json.dumps(d,ensure_ascii=False,indent=len(i[1]) if i else None)+("\n" if raw.endswith("\n") else "")
Fe=R/"🧪️tests/🚦️check-outcome-en1990-1/🥒️.feature"; s=Fe.read_text(); L=[l for l in s.split("\n") if "missing-inputs-rail" in l]; last=L[-1]; n=max(int(x) for x in re.findall(r"-mis-(\d+)",s))
new=[f"      | pass-mis-{n+k+1:02d} | shared://🚦️check-outcome/missing-inputs-rail/🔣️.json | en1990.a14.{c}.{m['id']} | unverifiedBasis | 0 | 1e-6 |" for k,c in enumerate(("deflection","deflection-w3","vibration"))]
out[Fe]=s.replace(last,"\n".join([last]+new))
t=I/"🧪️tests/🔬️compliance-report/🦀️.rs"
out[t]=t.read_text().rstrip("\n")+'''

#[test]
fn a_deflection_or_frequency_without_its_limit_is_unverified_and_names_the_limit_field() {
    let mut doc = missing_input_document("bridge-sls-pass");
    let member = &mut doc.members[0];
    (member.deflection_limit_ratio, member.deflection_limit_ratio_w3, member.deflection_w3) = (0.0, 0.0, 0.005);
    (member.vibration_frequency, member.vibration_frequency_min) = (5.5, 0.0);
    let report = evaluate(&doc);
    for (key, field) in [("deflection", "deflectionLimitRatio"), ("deflection-w3", "deflectionLimitRatioW3"), ("vibration", "vibrationFrequencyMin")] {
        let id = format!("en1990.a14.{key}.beam-B1");
        let check = report.checks.iter().find(|check| check.id == id).expect(&id);
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
        assert!(format!("{:?}", check.remedies).contains(field), "{id}: {:?}", check.remedies);
    }
}
'''
for p,s in out.items():
    if "--write" in sys.argv: p.write_text(s)
print(len(out),"files",new)
