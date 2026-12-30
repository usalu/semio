import glob,json,re,sys
S=glob.glob('/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/*/🧬️schema')[0][:-len('/🧬️schema')]
K=S+'/🧬️schema/💡️inferences/⚖️checks'; O=S+'/🔮️oracles/⚖️compliance/📐️clause-forms'
files={}
def ed(path,pairs):
    t=files.get(path) or open(path,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1,(path[-45:],t.count(a),a[:100]); t=t.replace(a,b)
    files[path]=t
ed(K+'/🪝️fastenings/🦀️.rs',[
('''    let s2 = c.o("s2", 0.0);
    let ratio = 1.0 + (s2 / (4.0 * c1)).clamp(0.0, 1.0);
    let nrk = n0 * ratio * c.o("psi_h_nb", 1.0);
''','''    let (left, right) = (c.o("c2_left", 1e9).max(0.0), c.o("c2_right", 1e9).max(0.0));
    let ratio = (left.min(2.0 * c1) + c.o("s2", 0.0).clamp(0.0, 4.0 * c1) + right.min(2.0 * c1)) / (4.0 * c1);
    let psi_s = (0.7 + 0.3 * left.min(right) / (2.0 * c1)).min(1.0);
    let nrk = n0 * ratio * psi_s * c.o("psi_h_nb", 1.0);
'''),
('''"N_Rk,cb", nrk, format!("N⁰ = {}", f(n0)))];''','''"N_Rk,cb", nrk, format!("N⁰ = {}, A_c,Nb/A_0 = {}, ψ_s,Nb = {}", f(n0), f(ratio), f(psi_s)))];'''),
('&["fck", "c1", "hef", "dh", "d", "s2", "n_ed", "gamma_inst", "psi_h_nb"]','&["fck", "c1", "hef", "dh", "d", "s2", "c2_left", "c2_right", "n_ed", "gamma_inst", "psi_h_nb"]'),
])
ed(K+'/🕳️punching-and-struts/🦀️.rs',[
('''    let (mut worst, mut at) = (0.0f64, 0.0);
    let n = 40;
''','''    let (f1, f2) = (c.o("footing_c1", 1e9), c.o("footing_c2", 1e9));
    for (column, footing, keys) in [(c1, f1, ["c1", "footing_c1"]), (c2, f2, ["c2", "footing_c2"])] {
        if column > footing { return Err(Refusal::inconsistent(&keys)); }
    }
    let (mut worst, mut at) = (f64::NEG_INFINITY, 0.0);
    let n = 40;
'''),
('''        let u = 2.0 * (c1 + c2) + 2.0 * PI * a;
        let dv = sg * (c1 * c2 + 2.0 * a * (c1 + c2) + PI * a * a);
        let util = beta * (ved - dv) / (u * d) / (vrdc * 2.0 * d / a);
        if util > worst { worst = util; at = a; }
    }
''','''        let (x, y) = (c1 + 2.0 * a, c2 + 2.0 * a);
        let closed = (x <= f1 && y <= f2).then(|| (2.0 * (c1 + c2) + 2.0 * PI * a, c1 * c2 + 2.0 * a * (c1 + c2) + PI * a * a));
        for (u, inside) in [closed, (y <= f2).then_some((2.0 * f1, f1 * y)), (x <= f1).then_some((2.0 * f2, f2 * x))].into_iter().flatten() {
            let util = beta * (ved - sg * inside) / (u * d) / (vrdc * 2.0 * d / a);
            if util > worst { worst = util; at = a; }
        }
    }
    if worst == f64::NEG_INFINITY {
        return Err(Refusal::unconfirmed("rule.footing-within-half-depth", &["footing_c1", "footing_c2"], "The footing ends within half the effective depth from the column; the program has no confirmed rule for its punching", "Das Fundament endet innerhalb der halben statischen Nutzhöhe neben der Stütze; das Programm hat keine bestätigte Regel für sein Durchstanzen"));
    }
    let worst = worst.max(0.0);
'''),
('/// 🧱 Strut stress limit σ_Rd,max for the strut kind','/// 🧱 Strut stress limit σ_Rd,max for the strut kind'),
('pub fn p06(c: &Case) -> R {','''/// 🦶️ Punching of a column in the middle of a footing: of all perimeters at 0.5d to 2d that lie inside the footing the governing one, closed around the column or led straight across the footing to two opposite edges.
pub fn p06(c: &Case) -> R {'''),
('&["fck", "d", "v_ed", "c1", "c2", "rho_ly", "rho_lz", "sigma_gd", "beta"]','&["fck", "d", "v_ed", "c1", "c2", "footing_c1", "footing_c2", "rho_ly", "rho_lz", "sigma_gd", "beta"]'),
])
ed(K+'/🌉️bridges-and-liquid/🦀️.rs',[
('''fn br07(c: &Case) -> R {
    let mut case = c.clone();
''','''/// 🛞️ Punching under a wheel load on its print, spread by the slab depth and cut at the free slab edges; where a contour to one or both edges is the shortest one, the loaded area counts as an edge or a corner column.
fn br07(c: &Case) -> R {
    let mut case = c.clone();
'''),
('''    case.num.insert("c1".into(), wheel + h);
    case.num.insert("c2".into(), wheel + h);
''','''    let side = |key: &str| {
        let e = c.o(key, 1e9);
        if e < 0.0 { Err(Refusal::out_of_range(key, 0.0..)) } else { Ok((wheel + 0.5 * h + e.min(0.5 * h), (e - 0.5 * h).max(0.0))) }
    };
    let (mut first, mut second) = (side("e1")?, side("e2")?);
    let reach = 2.0 * c.pos("d")?;
    let contour = |a: Option<f64>, b: Option<f64>| super::punching_and_struts::shortest_perimeter(first.0, second.0, reach, a, b);
    let (around, to_first, to_second, to_both) = (contour(None, None), contour(Some(first.1), None), contour(None, Some(second.1)), contour(Some(first.1), Some(second.1)));
    let position = if to_both < to_first.min(to_second) { "corner" } else if to_first.min(to_second) < around { "edge" } else { "interior" };
    if to_second < to_first { std::mem::swap(&mut first, &mut second); }
    for (key, value) in [("c1", first.0), ("e1", first.1), ("c2", second.0), ("e2", second.1)] {
        case.num.insert(key.into(), value);
    }
'''),
('''    case.text.insert("position".into(), "interior".into());
    case.num.remove("beta_computed");
''','''    case.text.insert("position".into(), position.into());
    case.num.remove("beta_computed");
'''),
('&["fck", "d", "h", "q_wheel", "wheel_print", "rho_ly", "rho_lz", "sigma_cp"], &["ndp.en1990.gQ.road.str.A2", ','&["fck", "d", "h", "q_wheel", "wheel_print", "e1", "e2", "rho_ly", "rho_lz", "sigma_cp"], &["ndp.en1990.gQ.road.str.A2", "ndp.en1992.beta-interior", "ndp.en1992.beta-edge", "ndp.en1992.beta-corner", '),
])
ed(K+'/🗄️registry/🕳️assumed-inputs/🦀️.rs',[('valid(&["P-01", "P-02", "P-03", "P-04", "P-05", "P-07", "BR-07"], &["e1", "e2"]','valid(&["P-01", "P-02", "P-03", "P-04", "P-05", "P-07"], &["e1", "e2"]')])
ed(K+'/🗄️registry/🗂️cases/🌱️demo/🦀️.rs',[('Demo { entry: "FA-06", numbers: &[("gamma_inst", 1.0)]','Demo { entry: "FA-06", numbers: &[("c2_left", 1000.0), ("c2_right", 1000.0), ("gamma_inst", 1.0)]')])
DJ=K+'/🗄️registry/🗂️cases/🌱️demo/🔣️.json'
t=open(DJ,encoding='utf-8').read(); t2,n=re.subn(r'("FA-06": \{\s*"numbers": \{)(\s*)("gamma_inst")',r'\1\2"c2_left": 1000,\2"c2_right": 1000,\2\3',t); assert n==1; json.loads(t2); files[DJ]=t2
new=[('e1','BR-07','Distance e_1 from the wheel print to the nearest free slab edge','Abstand e_1 der Radaufstandsfläche vom nächsten freien Plattenrand',3000.0,'bri:br07'),
     ('e2','BR-07','Distance e_2 from the wheel print to the free slab edge at right angles to it','Abstand e_2 der Radaufstandsfläche vom rechtwinklig dazu liegenden freien Plattenrand',3000.0,'bri:br07'),
     ('footing_c1','','Footing side parallel to c_1, column in the middle','Fundamentseite parallel zu c_1, Stütze mittig',3000.0,'pun:p06'),
     ('footing_c2','','Footing side parallel to c_2, column in the middle','Fundamentseite parallel zu c_2, Stütze mittig',3000.0,'pun:p06')]
IR=K+'/🗄️registry/📚️inputs/🦀️.rs'; IJ=K+'/🗄️registry/📚️inputs/🔣️.json'
r=open(IR,encoding='utf-8').read().split('\n'); j=open(IJ,encoding='utf-8').read(); order=[e['key'] for e in json.loads(j)['inputs']]
for key,scope,en,de,ex,note in new:
    row=f'    InputSpec::number("{key}", "{en}", "{de}", UnitId::Millimetre).example({ex})'+(f'.scope("{scope}")' if scope else '')+','
    before=[k for k in order if k==key] and key or max(k for k in order if k<key)
    i=max(n for n,l in enumerate(r) if re.match(r'    InputSpec::\w+\("'+re.escape(before)+'"',l)); r.insert(i+1,row)
    blocks=list(re.finditer(r'    \{\n(?:      .*\n)+?    \}',j)); last=[b for b in blocks if f'"key": "{before}",' in b.group()][-1]
    obj={"key":key,"scope":scope,"kind":"number","en":en,"de":de,"confidence":"high","note":note,"unit":"mm","unitId":"Millimetre","example":ex}
    b='\n'.join('    '+l for l in json.dumps(obj,ensure_ascii=False,indent=2).split('\n'))
    j=j[:last.end()]+',\n'+b+j[last.end():]; order=[e['key'] for e in json.loads(j)['inputs']]; print('after',before,key)
files[IR]='\n'.join(r); files[IJ]=j
assert len(json.loads(j)['inputs'])==len(re.findall(r'^    InputSpec::',files[IR],re.M)),(len(json.loads(j)['inputs']),len(re.findall(r'^    InputSpec::',files[IR],re.M)))
A=K+'/⚓️anchor-evaluation/🦀️.rs'; t=open(A,encoding='utf-8').read()
def concrete(t,var,idn,ed_,rd,note,far):
    i=t.index(f'    let {var} = CheckResult::assess(format!("en1992-4.{idn}.')
    e=t.index('    out.push(',i); block=t[i:e]
    if note: assert block.count(f'noted(&{note}, l(')==1; block=block.replace(f'noted(&{note}, l(',f'noted(&{far}, l(')
    return t[:i]+block+f'    let {var} = open_edges({var}, {ed_} / {rd});\n'+t[e:]
for a in [('c','cone','n_ed','n_rd_c.max(1.0)','no_pull','far_pull'),('sp','splitting','n_ed','n_rd_sp.max(1.0)','no_pull','far_pull'),('pr','pryout','v_ed','n_rd_pr.max(1.0)','no_push','far_push'),('e','edge','v_ed','v_rd.max(1.0)','no_push','far_push')]: t=concrete(t,*a)
i=t.index('    let ix = CheckResult'); e=t.index('    out.push(',i); b=t[i:e]
assert b.count('.explanation(l(')==1 and b.rstrip().endswith('));')
b=b.replace('.explanation(l(','.explanation(noted(&FAR_EDGES.copy(), l('); b=b.rstrip()[:-3]+')));\n    let ix = open_edges(ix, inter);\n'; t=t[:i]+b+t[e:]
files[A]=t
ed(A,[
('''    let factor = |e: &DesignEffects| record_ndp_reads''','''    let far = l(FAR_EDGES.0, FAR_EDGES.1);
    let (far_pull, far_push) = (noted(&no_pull, far.clone()), noted(&no_push, far.clone()));
    let factor = |e: &DesignEffects| record_ndp_reads'''),
('noted(&FAR_EDGES.copy(), l(','noted(&far, l('),
('''/// 📚 The registry row of the γ_c that''','''/// 🧱 What the concrete checks of an anchor assume, because the document has no field for it, in English and German.
const FAR_EDGES: (&str, &str) = (
    " Assumed because the document has no field for them: a second edge distance c2 out of reach and a member thickness h of 2 h_ef; no compliant verdict. Verify both separately.",
    " Angenommen, weil das Dokument dafür kein Feld hat: ein zweiter Randabstand c2 außer Reichweite und eine Bauteildicke h von 2 h_ef; kein Konformitätsnachweis. Beides gesondert nachweisen.",
);

/// 🧱 A concrete check under [`FAR_EDGES`]: it stays open while it holds and keeps its failure.
fn open_edges(check: CheckBuilder, utilisation: f64) -> CheckBuilder {
    if within_limit(utilisation) { check.status(CheckStatus::UnverifiedBasis) } else { check }
}

/// 📚 The registry row of the γ_c that'''),
])
ed(O+'/🪝️fastenings/🐍️.py',[
('* side_width([0.0, n.get("s2", 0.0)], 2 * n["c1"]) / (4 * n["c1"]) *','* blowout_width / (4 * n["c1"]) * psi_s *'),
('''    a_h = math.pi / 4 * (n["dh"] ** 2 - n["d"] ** 2)
    n_rk = 8.7''','''    a_h = math.pi / 4 * (n["dh"] ** 2 - n["d"] ** 2)
    left, right, s2 = n.get("c2_left", 1e9), n.get("c2_right", 1e9), n.get("s2", 0.0)
    blowout_width = unary_union([box(p - 2 * n["c1"], 0.0, p + 2 * n["c1"], 1.0) for p in (0.0, s2)]).intersection(box(-left, 0.0, s2 + right, 1.0)).area
    psi_s = min(1.0, 0.7 + 0.3 * min(left, right) / (2 * n["c1"]))
    n_rk = 8.7'''),
('''def side_width(positions, reach):
    """📐 Width of the union of the breakout bodies of a row of anchors along the edge, each `reach` wide to both sides."""
    return unary_union([box(p - reach, 0.0, p + reach, 1.0) for p in positions]).area


''',''),
])
ed(O+'/🕳️punching/🐍️.py',[
('''    column = box(0, 0, c1, c2)

    def util(a):
        zone = column.buffer(a, quad_segs=256)
        return -n.get("beta", 1.0) * (v_ed - sigma * zone.area) / (zone.exterior.length * d) / (vrdc * 2 * d / a)
''','''    f1, f2 = n.get("footing_c1", 1e6), n.get("footing_c2", 1e6)
    footing = box(-f1 / 2, -f2 / 2, f1 / 2, f2 / 2)

    def util(a):
        worst = 0.0
        for half1, half2 in ((c1 / 2, c2 / 2), (1e7, c2 / 2), (c1 / 2, 1e7)):
            zone = box(-half1, -half2, half1, half2).buffer(a, quad_segs=256)
            if (half1 < 1e7 and half1 + a > f1 / 2) or (half2 < 1e7 and half2 + a > f2 / 2):
                continue
            length = LineString(zone.exterior.coords).intersection(footing).length
            worst = min(worst, -n.get("beta", 1.0) * (v_ed - sigma * zone.intersection(footing).area) / (length * d) / (vrdc * 2 * d / a))
        return worst
'''),
])
ed(O+'/🌉️bridges-and-liquid/🐍️.py',[
('''    size = n.get("wheel_print", 400.0) + n["h"]
    return shared.REGISTRY["P-03@clause"](derived(case, num={"c1": size, "c2": size, "v_ed": ndp("ndp.en1990.gQ.road.str.A2", case["annex"]) * n["q_wheel"]}, text={"position": "interior"}))
''','''    wheel, h = n.get("wheel_print", 400.0), n["h"]
    sides = [(wheel + h / 2 + min(e, h / 2), max(e - h / 2, 0.0)) for e in (n.get("e1", 1e6), n.get("e2", 1e6))]
    plain = {**case, "num": {k: v for k, v in n.items() if k not in ("e1", "e2")}, "text": {"position": "interior"}}
    length = lambda **edges: shared.REGISTRY["P-01"](derived(plain, num={"c1": sides[0][0], "c2": sides[1][0], **edges}, text={"position": "interior"}))["u1"]
    around, first, second, both = length(), length(e1=sides[0][1]), length(e2=sides[1][1]), length(e1=sides[0][1], e2=sides[1][1])
    position = "corner" if both < min(first, second) - 1e-9 else "edge" if min(first, second) < around - 1e-9 else "interior"
    (c1, e1), (c2, e2) = sides[::-1] if second < first - 1e-12 else sides
    return shared.REGISTRY["P-03@clause"](derived(plain, num={"c1": c1, "c2": c2, "e1": e1, "e2": e2, "v_ed": ndp("ndp.en1990.gQ.road.str.A2", case["annex"]) * n["q_wheel"]}, text={"position": position}))
'''),
])
V=S+'/🧬️schema/🧪️tests/🧫️vectors/catalogue.json'; raw=open(V,encoding='utf-8').read(); assert raw.endswith('\n ]\n}\n')
base={"fck":35,"d":250,"h":300,"q_wheel":300000,"wheel_print":400,"rho_ly":0.01,"rho_lz":0.01}; foot={"fck":25,"d":450,"v_ed":1500000,"c1":400,"c2":400,"rho_ly":0.005,"rho_lz":0.005,"sigma_gd":0.2,"beta":1.1}
vec=[("FA-06","De",1e-6,{"fck":30,"c1":60,"hef":200,"dh":30,"d":16,"s2":80,"c2_left":70,"c2_right":500,"n_ed":20000}),
     ("P-06","De",2e-3,{**foot,"footing_c1":1300,"footing_c2":4000}),("P-06","En",2e-3,{**foot,"footing_c1":4000,"footing_c2":4000}),
     ("BR-07","De",1e-4,{**base,"e1":100,"e2":5000}),("BR-07","En",1e-4,{**base,"e1":600,"e2":300}),("BR-07","De",1e-4,{**base,"e1":5000,"e2":0})]
files[V]=raw[:-len('\n ]\n}\n')]+''.join(',\n'+'\n'.join('  '+l for l in json.dumps({"id":i,"annex":a,"tol":t,"num":{k:float(v) for k,v in n.items()},"text":{},"list":{}},indent=1).split('\n')) for i,a,t,n in vec)+'\n ]\n}\n'; json.loads(files[V])
adds=[('br-07','fck',(('e1',3000),('e2',3000))),('fa-06','d',(('c2_left',1000),('c2_right',1000))),('p-06','rho_ly',(('footing_c1',3000),('footing_c2',3000)))]
F=S+'/🧪️tests/🧫️fixtures/'
for p in [F+'🎪️showcase/🔣️.json',F+'📇️catalogue/📚️demo-document/🔣️.json']+[F+'🚦️check-outcome/'+n+'/🔣️.json' for n in ('torsion-strut-fail','torsion-strut-pass','rc-building-showcase-pass','rc-building-showcase-fail')]:
    t=open(p,encoding='utf-8').read()
    for c,k,vals in adds:
        assert t.count(f'"case-{c}"')==1,(p[-40:],c); i=t.index(f'"case-{c}"')
        m=re.compile(r'\{(\s*)"id":(\s*)"'+k+r'",(\s*)"value":(\s*)[0-9.]+(\s*)\}(,?\s*)').search(t,i); assert m and m.start()-i<2500 and m.group(6).startswith(',')
        ins=''.join('{%s"id":%s"%s",%s"value":%s%s.0%s}%s'%(m.group(1),m.group(2),x,m.group(3),m.group(4),v,m.group(5),m.group(6)) for x,v in vals); t=t[:m.start()]+ins+t[m.start():]
    d=json.loads(t); got={c['entryId']:[x['id'] for x in c['numbers']] for c in d['cases'] if c['entryId'] in('BR-07','FA-06','P-06')}; assert all(v==sorted(v) for v in got.values()),got
    files[p]=t
D=glob.glob(S+'/🖼️assets/🏢️rc-building-showcase/🏢️rc-building-showcase/🗣️.dsl.semio')[0]; t=open(D,encoding='utf-8').read()
for c,k,vals in adds:
    i=t.index(f'  case-{c} '); e=t.index('\n',i); line=t[i:e]; assert line.count(' {id=%s value='%k)==1
    t=t[:i]+line.replace(' {id=%s value='%k,''.join(' {id=%s value=%d}'%x for x in vals)+' {id=%s value='%k)+t[e:]
files[D]=t
C=S+'/🧬️schema/🧪️tests/📇️catalogue/🦀️.rs'
anchor='/// 📏️ The control perimeter is the shortest one:'
ed(C,[(anchor,'''/// 🕳️ An edge or a footing size that is not entered leaves the case open and is named; a nearer edge or a smaller footing never helps.
#[test]
fn a_near_edge_is_asked_for_and_never_raises_a_resistance() {
    use semio_s_plugin_norm_compliance::design_case::DesignCase;
    let demo = |id: &str| case_input(DE, &DesignCase::from(&catalogue_demo_cases().into_iter().find(|row| row.entry_id == id).expect("demo case")));
    for (id, keys) in [("FA-06", ["c2_left", "c2_right"]), ("P-06", ["footing_c1", "footing_c2"]), ("BR-07", ["e1", "e2"])] {
        let full = demo(id).with_n("sigma_gd", 0.0);
        for key in keys {
            let mut blank = full.clone();
            blank.num.remove(key);
            let rows = evaluate_case(id, &blank);
            assert!(rows.iter().any(|row| open_and_naming(row, key)), "{id} names {key}");
            assert!(rows.iter().all(|row| matches!(row.status, CheckStatus::Fail | CheckStatus::UnverifiedBasis)), "{id} without {key}");
            let of = |value: f64| u(id, &full.clone().with_n(key, value), "util");
            assert!((9..60).all(|i| of(f64::from(i) * 50.0) >= of(f64::from(i + 1) * 50.0) - 1e-9), "{id} {key}");
        }
    }
    assert!(evaluate_outcomes("P-06", &demo("P-06").with_n("footing_c1", 300.0)).is_err_and(|refusal| refusal.fields == ["c1", "footing_c1"]));
    assert!(evaluate_outcomes("BR-07", &demo("BR-07").with_n("e1", -1.0)).is_err_and(|refusal| refusal.fields == ["e1"]));
}

/// ⚓️ The concrete checks of a document anchor name the second edge and the member thickness that no field holds, and none of them is a compliant verdict.
#[test]
fn an_anchor_names_the_edge_and_the_thickness_the_document_does_not_hold() {
    let document = semio_s_artifact_norm_en1992_model::En1992Snapshot::default();
    let rows = evaluate_anchor_unsolved(&document, &document.anchors[0]);
    for part in ["cone", "splitting", "pryout", "edge", "interaction"] {
        let row = rows.iter().find(|row| row.id.starts_with(&format!("en1992-4.{part}."))).expect(part);
        assert!(matches!(row.status, CheckStatus::Fail | CheckStatus::UnverifiedBasis), "{part}");
        assert!(row.explanation.en.contains("second edge distance c2") && row.explanation.de.contains("Bauteildicke h"), "{part}: {}", row.explanation.de);
    }
}

'''+anchor)])
if '--apply' in sys.argv:
    for p,t in files.items(): open(p,'w',encoding='utf-8').write(t)
    print('applied',len(files))
else: print('dry',len(files)); print(files[A][files[A].index('let ix ='):][:1700])
