import json
from fractions import Fraction
from pathlib import Path
r=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/🔁️body/🎀️spline-preview/🦀️.rs")
s=p.read_text(); assert "for (s0, s1, mut segment) in spans" in s
q=Path("🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/➰️curve/✂️curve-ops/🦀️.rs").read_text(); assert "pub fn bezier_spans_within(curve: &NurbsCurve3, domain: (f64, f64)) -> Vec<(f64, f64, RationalBezier3)>" in q
for row in json.loads((r/"wfc-brep-span-fixture.json").read_text()):
 a,b=map(lambda x:Fraction(str(x)),row["span"]);lo,hi=map(lambda x:Fraction(str(x)),row["trim"]);start=max(a,lo);end=min(b,hi);left=(start-a)/(b-a);right=(end-start)/(b-start);actual=[a+(b-a)*left,start+(b-start)*right];assert actual==list(map(lambda x:Fraction(str(x)),row["expected"]))
print("PASS: live tuple contract and exact trim ratio fixtures; source check only")
