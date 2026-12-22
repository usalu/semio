from pathlib import Path
import json, subprocess
root=next(Path("✏️s").rglob("🔍️draft-preview/literal.rs")).parent.parent
s=(root/"📊️distributions/🦀️.rs").read_text(); s=s[s.index("fn distribution_value"): ].replace("pub(super) fn", "fn").replace("super::DIV0", "DIV0")
f=next(Path("✏️s").rglob("🧫️fixtures/📊️distributions.json")); fixture=json.loads(f.read_text())
source="""#![allow(dead_code)]
enum Val { Num(f64) } enum Fail { Excel(&'static str), Unsupported } type Eval<T>=Result<T,Fail>; const DIV0:Fail=Fail::Excel("#DIV/0!"); const NUM:Fail=Fail::Excel("#NUM!"); const VALUE:Fail=Fail::Excel("#VALUE!"); fn finite(v:f64)->Eval<Val>{if v.is_finite(){Ok(Val::Num(v))}else{Err(NUM)}}
""" + s + "\nfn main(){\n"
for case in fixture["cases"]:
 name,args=case["formula"].split("("); args=",".join(repr(float(a)) for a in args.rstrip(")").split(",")); expected=repr(case["expected"]); source += f'let Ok(Val::Num(v))=distribution_value("{name}",&[{args}]) else {{panic!("{name} error")}}; let expected:f64={expected}; assert!((v-expected).abs() <= expected.abs()*2e-12+f64::MIN_POSITIVE*1e-12, "{case["formula"]} {{v}} {{expected}}");\n'
for case in fixture["errors"]:
 name,args=case["formula"].split("(");args=",".join(repr(float(a)) for a in args.rstrip(")").split(","));source += f'assert!(matches!(distribution_value("{name}",&[{args}]),Err(Fail::Excel("{case["expected"]}"))));\n'
for formula in fixture["unsupported"]:
 name,args=formula.split("(");args=",".join(repr(float(a)) for a in args.rstrip(")").split(","));source += f'assert!(matches!(distribution_value("{name}",&[{args}]),Err(Fail::Unsupported)));\n'
source += 'let Ok(Val::Num(v))=distribution_value("BINOM.DIST", &[0.0,100.0,1e-18,1.0]) else {panic!("tiny p")}; assert_eq!(v.to_bits(), 0.9999999999999999_f64.to_bits());\n'
source += "}\n"
ticket=next(Path(".🧬semio/🦑️repo/🎫️tickets").rglob("COMPLETE-XLSX-FORMULA-SUPPORT-AND-INTERACTIVE-EDITING"));out=ticket/"🗑️generated/distribution-check";out.parent.mkdir(exist_ok=True)
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-o",str(out),"-"],input=source,text=True,check=True);subprocess.run([str(out.resolve())],check=True)
