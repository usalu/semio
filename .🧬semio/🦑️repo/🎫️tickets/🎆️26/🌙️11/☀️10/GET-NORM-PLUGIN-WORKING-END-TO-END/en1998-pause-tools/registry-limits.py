import sys,re
p=sys.argv[1]; t=open(p,encoding='utf-8').read()
def sub(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:90]); t=t.replace(a,b)
sub('''    ("en1.modal.independent-period-ratio",''','''    ("en1.elevation.setback-max", "1", "EN 1998-1 4.2.3.3(5)", "largest set-back per floor over the plan dimension below", 0.20, "source not yet found (recollection of EN 1998-1 4.2.3.3(5)a)"),
    ("en1.modal.independent-period-ratio",''')
sub('''    ("en1.q.elevation-irregularity",''','''    ("en1.p-delta.theta-max", "1", "EN 1998-1 4.4.2.2(2)", "largest θ of the simplified amplification 1/(1-θ)", 0.2, "source not yet found (recollection of EN 1998-1 4.4.2.2(2))"),
    ("en1.plan.slenderness-max", "1", "EN 1998-1 4.2.3.2(5)", "largest plan slenderness λ = L_max/L_min", 4.0, "source not yet found (recollection of EN 1998-1 4.2.3.2(5))"),
    ("en1.q.elevation-irregularity",''')
sub('''    ("en2.psi-21.normal",''','''    ("en1.rc.beam.compression-steel-share", "1", "EN 1998-1 5.4.3.1.2(4)", "least ρ′/ρ in the critical regions of a beam", 0.5, "source not yet found (recollection of EN 1998-1 5.4.3.1.2(4)a, which asks for half of the tension reinforcement in addition to the compression reinforcement required by the verification)"),
    ("en2.psi-21.normal",''')
sub('''KOLIAS),
]
SPREADING''','''KOLIAS),
    ("en5.slope.min-safety-factor", "5", "EN 1998-5 4.1.3.3", "least factor of safety of a slope with design strengths", 1.0, "source not yet found (recollection of EN 1998-5 4.1.3.3: the limit state is reached at 1.0 once the strengths carry their partial factors)"),
]
SPREADING''')
sub('''SPLIT = [
''','''ABRUPT = ("EN 1998-1 4.2.3.3(3) only asks that stiffness and mass change without abrupt steps and, as far as this repository knows, gives no number", "EN 1998-1 4.2.3.3(3) verlangt nur, dass sich Steifigkeit und Masse ohne sprunghafte Änderungen ändern, und nennt nach Kenntnis dieses Repositorys keine Zahl")
ASSUMED = [
    ("en1.elevation.mass-ratio-max", "1", "EN 1998-1 4.2.3.3(3)", "largest seismic mass of a storey over that of the storey below", 1.5, (f"{ABRUPT[0]}; this repository takes 1.5, the mass irregularity of ASCE 7 as recalled", f"{ABRUPT[1]}; dieses Repository nimmt 1,5 an, die Massenunregelmäßigkeit nach ASCE 7 aus dem Gedächtnis")),
    ("en1.elevation.soft-storey-share", "1", "EN 1998-1 4.2.3.3(3)", "least stiffness of a storey over that of the storey above", 0.7, (f"{ABRUPT[0]}; this repository takes 0.70, the soft storey of ASCE 7 as recalled", f"{ABRUPT[1]}; dieses Repository nimmt 0,70 an, das weiche Geschoss nach ASCE 7 aus dem Gedächtnis")),
]
SPLIT = [
''')
sub('''def split(row):''','''def assumed(row):
    """✋️ A new own assumption with its reason in both languages."""
    return owned(added((*row[:5], "The value comes from recollection of another code")), row[5])


def split(row):''')
sub('((added, ROWS), (split, SPLIT))','((added, ROWS), (assumed, ASSUMED), (split, SPLIT))')
sub('four rows of the combination-pattern task, eleven rows whose value no standard gives, as own assumptions,','four rows of the combination-pattern task, five limits that the checks had only as numbers in the code, eleven rows whose value no standard gives and two new ones, as own assumptions,')
open(p,'w',encoding='utf-8').write(t)
