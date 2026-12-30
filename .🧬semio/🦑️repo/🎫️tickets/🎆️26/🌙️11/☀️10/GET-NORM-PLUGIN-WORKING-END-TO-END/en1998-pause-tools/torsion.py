"""🌀 Torsion factor by the clause: δ = 1 + 0.6 x/L_e with x = L_e/2 + e0; the 0.6 already holds e_ai = 0.05 L. Run on a tree with en1998-rules.patch: torsion.py <subset folder>/"""
import sys,json,copy
S=sys.argv[1]
def ed(p,*prs):
    t=open(S+p,encoding='utf-8').read()
    for a,b in prs: assert t.count(a)==1,(p,t.count(a),a[:90]); t=t.replace(a,b)
    open(S+p,'w',encoding='utf-8').write(t)
C='semio_s_plugin_norm_compliance::'
ed('🧬️schema/📐️formulas/🦀️.rs',('    /// 🌀 Accidental torsion amplification δ = 1 + 0.6·x/L_e (EN 1998-1 §4.3.3.2.4(2)); x = distance of the element from the centre of mass, L_e = distance of the outermost resisting elements.\n',
'''    /// 🌀 Accidental eccentricity e_ai / L_i (EN 1998-1 §4.3.2) that the factor 0.6 of [`torsion_amplification`] already contains.
    pub const ACCIDENTAL_ECCENTRICITY_RATIO: f64 = 0.05;

    /// 🌀 Accidental torsion amplification δ = 1 + 0.6·x/L_e (EN 1998-1 §4.3.3.2.4(1)); x = distance of the element from the centre of mass without e_ai, L_e = distance of the outermost resisting elements.
'''))
ST='🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs'
ed(ST,('/// 🏬 Checks the accidental torsion amplified','''/// 🌀 Leaves a `check` that does not fail open when the entered accidental eccentricity exceeds the 0.05 L that the factor 0.6 of δ covers.
fn within_covered_eccentricity(check: semio_s_plugin_norm_compliance::CheckBuilder, building: &semio_s_artifact_norm_en1998_model::En1998Building, bid: &str, bpath: &str) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let entered = building.accidental_eccentricity_ratio;
    if entered <= part_1::ACCIDENTAL_ECCENTRICITY_RATIO + 1e-9 {
        return check;
    }
    check
        .evidence_only(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(lc(
            &format!("The factor δ = 1 + 0.6·x/L_e covers an accidental eccentricity of 0.05·L; {entered} is entered."),
            &format!("Der Faktor δ = 1 + 0.6·x/L_e deckt eine zufällige Exzentrizität von 0.05·L ab; eingetragen ist {entered}."),
        ))
        .remedy(Remedy::advisory(
            SubjectRef::new(bid, format!("{bpath}.accidentalEccentricityRatio"), lc("Accidental eccentricity ratio", "Zufällige Exzentrizität")),
            lc("Enter 0.05, or determine the effects of the larger eccentricity with a spatial model.", "0.05 eintragen oder die Wirkungen der grösseren Exzentrizität mit einem räumlichen Modell bestimmen."),
        ))
}

/// 🏬 Checks the accidental torsion amplified'''),
('(e0, centre_ndps)','((e0, worst_storey), centre_ndps)'),('            (cm - cs).abs()\n        }).fold(0.0_f64, f64::max));\n        let e_ai = building.accidental_eccentricity_ratio.max(0.0) * plan_w;\n','            ((cm - cs).abs(), s.id.as_str())\n        }).fold((0.0_f64, ""), |worst, next| if next.0 > worst.0 { next } else { worst }));\n'),
('0.5 * l_e + e0 + e_ai;','0.5 * l_e + e0;'),
('&format!("e_ai={e_ai:.3} m, e0(max over storeys)={e0:.3} m, x={x:.3} m,','&format!("e0(max over storeys)={e0:.3} m, x=L_e/2+e0={x:.3} m; the factor 0.6 contains e_ai=0.05·L,'),
('&format!("e_ai={e_ai:.3} m, e0 (Maximum über Geschosse)={e0:.3} m, x={x:.3} m,','&format!("e0 (Maximum über Geschosse)={e0:.3} m, x=L_e/2+e0={x:.3} m; der Faktor 0.6 enthält e_ai=0.05·L,'),
('''Remedy::at_most(
                SubjectRef::new(bid, format!("{bpath}.accidentalEccentricityRatio"), lc("Accidental eccentricity ratio", "Zufällige Exzentrizität")),
                q_dim(building.accidental_eccentricity_ratio),
                q_dim(0.0),
''','''Remedy::advisory(
                SubjectRef::new(bid, format!("{bpath}.storeys[id={worst_storey}].{}", if system.direction == semio_s_artifact_norm_en1998_model::AnalysisDirection::Y { "centreOfMassXM" } else { "centreOfMassYM" }), lc("Centre of mass", "Massenmittelpunkt")),
'''),
('            tor = open(tor, &[ecc','            tor = open(within_covered_eccentricity(tor, building, bid, bpath), &[ecc'),
('            sc = open(sc, &[drift','            sc = open(within_covered_eccentricity(sc, building, bid, bpath), &[drift'))
ed('🎬️scene/🧮️response/🦀️.rs',('+ e0 + building.accidental_eccentricity_ratio.max(0.0) * plan, plan','+ e0, plan'))
ed('🔮️oracles/🚦️check-outcome/🐍️.py',('(0.5 * across + e0 + max(b["accidentalEccentricityRatio"], 0.0) * across) /','(0.5 * across + e0) /'),('            if lx > 0 and ly > 0:\n                across = lx if','            delta = 1.0\n            if lx > 0 and ly > 0:\n                across = lx if'),('v_amplified = shear[i] * amplification(theta)','v_amplified = shear[i] * delta * amplification(theta)'))
M='🔮️oracles/🕳️missing-inputs/🐍️.py'; t=open(S+M,encoding='utf-8').read()
a='b["accidentalEccentricityRatio"]'; print([l.strip()[:150] for l in t.split('\n') if a in l]); n=t.count(a); assert n==2; t=t.replace(a,'covered(b["accidentalEccentricityRatio"])')
i=t.index('\ndef '); t=t[:i]+'\ndef covered(ratio):\n    """🌀 The accidental eccentricity as entered up to the 0.05 L that the 0.6 of EN 1998-1 4.3.3.2.4(1) contains; a larger one counts as missing."""\n    return ratio if ratio <= 0.05 + 1e-9 else 0.0\n\n'+t[i:]; open(S+M,'w',encoding='utf-8').write(t)
# expected rows (the old storey shears held no factor at all), from the clause and the plan of each document
B=S+'🧪️tests/🧫️fixtures/🚦️check-outcome/'; F='🧪️tests/🚦️check-outcome-en1998-1/🥒️.feature'; t=open(S+F,encoding='utf-8').read(); out=[]
for l in t.split('\n'):
    c=[q.strip() for q in l.split('|')]
    if len(c)>6 and ('.storeyForces.' in c[3] or c[3].endswith('.torsion')) and c[4]!='check' and float(c[5])>0:
        d=json.load(open(B+c[2].split('check-outcome/')[1],encoding='utf-8')); _,_,bid,sid,*_=c[3].split('.'); b=next(q for q in d['buildings'] if q['id']==bid); s=next(q for q in b['systems'] if q['id']==sid); y=s['direction'].lower()=='y'
        L=b['planWidthM'] if y else b['planLengthM']; k='X' if y else 'Y'; e0=max(abs(q[f'centreOfMass{k}M']-q[f'centreOfStiffness{k}M']) for q in b['storeys']) if b['storeys'] else 0
        clause=1+0.6*(L/2+e0)/L; twice=clause+0.6*b['accidentalEccentricityRatio']; old=float(c[5])
        new=clause/1.6 if c[3].endswith('.torsion') else old*clause
        if c[4]=='fail' and c[3].endswith('.torsion'): new=max(new,1.0)
        text=f'{new:.9f}'.rstrip('0').rstrip('.'); print(c[1],c[3],'L',L,'e0',e0,'δ',round(twice,4),'→',round(clause,4),':',c[5],'→',text); l=l.replace(f'| {c[5]} |',f'| {text} |',1)
    out.append(l)
t='\n'.join(out); d=json.load(open(B+'seismic-rich-pass/🔣️.json',encoding='utf-8')); q={k:([] if isinstance(v,list) else v) for k,v in d.items()}; q['buildings']=[next(b for b in d['buildings'] if b['id']=='bldg-office')]; q['buildings'][0]['accidentalEccentricityRatio']=0.1
import os; os.makedirs(B+'seismic-larger-eccentricity'); json.dump(q,open(B+'seismic-larger-eccentricity/🔣️.json','w',encoding='utf-8'),ensure_ascii=False,indent=2); open(B+'seismic-larger-eccentricity/🔣️.json','a').write('\n')
anchor=next(l for l in t.split('\n') if '| forgotten-07 |' in l); row=lambda i,c:f'      | {i} | shared://🚦️check-outcome/seismic-larger-eccentricity/🔣️.json | en1998.1.bldg-office.sys-x.{c} | unverifiedBasis | 0 | 1e-6 |'
t=t.replace(anchor,anchor+'\n'+row('eccentricity-01','torsion')+'\n'+row('eccentricity-02','storeyForces.s2')); open(S+F,'w',encoding='utf-8').write(t)
ed('🧬️schema/🧪️tests/⚖️compliance/🦀️.rs',('    assert!(explanation(".sys-y.torsion").contains("L_e=30.0"), "{}", explanation(".sys-y.torsion"));\n','''    assert!(explanation(".sys-y.torsion").contains("L_e=30.0"), "{}", explanation(".sys-y.torsion"));
    for id in [".sys-x.torsion", ".sys-y.torsion"] {
        assert!((find(&report, id).computed.value - 1.3).abs() < 1e-12, "δ at the edge of a symmetric plan is 1 + 0.6·0.5, without e_ai");
    }
    for building in &mut snap.buildings {
        building.accidental_eccentricity_ratio = 0.1;
    }
    let larger = inferences::evaluate(&snap);
    for check in larger.checks.iter().filter(|check| check.id.ends_with(".torsion") || check.id.contains(".storeyForces.")) {
        assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{}: δ covers 0.05·L only", check.id);
    }
'''))
