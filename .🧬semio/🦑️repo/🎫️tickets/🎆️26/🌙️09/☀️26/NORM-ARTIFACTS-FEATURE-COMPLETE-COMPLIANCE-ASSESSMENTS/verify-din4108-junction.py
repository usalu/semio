# 🌡️ Compile the actual catalogue module against a narrow host stub and compare its output with SymPy.
import json, pathlib, subprocess, sys, tempfile
import sympy

sys.dont_write_bytecode = True
from din4108_witness_compiler import witness_compiler
root = pathlib.Path.cwd()
ticket = pathlib.Path(__file__).parent
checks = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks'
source = checks / '🧱️part-2-minimum-insulation/📋️scope/🌉️junction/🦀️.rs'
rows = json.loads((checks / '🧱️part-2-minimum-insulation/📋️scope/🧪️tests/🌉️junction.json').read_text(encoding='utf-8'))
generated = ticket / '🗑️generated'
generated.mkdir(parents=True, exist_ok=True)
stub = (ticket / 'din4108-witness-host.rs').read_text(encoding='utf-8') + r'''#[path="SOURCE"] mod junction;
use design_case::CaseCatalogue;
use junction::JunctionCases;
fn main(){let e=junction::JunctionCases::entries().remove(0);let mut c=JunctionCases::new_document_case(&e,"test");
 for(k,v)in[("junction_id","J1"),("junction_scope","residential"),("junction_location","construction"),("junction_scope_evidence","scope"),("junction_worst_point","corner"),("junction_evidence","calculation")]{c.values.texts.insert(k.into(),v.into());}
 for(k,v)in[("junction_theta_i",20.0),("junction_theta_e",-5.0),("junction_rsi",0.25),("junction_rse",0.04),("junction_rh",50.0)]{c.values.numbers.insert(k.into(),v);}
 for(method,key,value)in CASES {c.values.texts.insert("junction_method".into(),method.into());c.values.numbers.insert(key.into(),value);println!("{:?}",junction::JunctionCases::evaluate(&e,AnnexChoice::De,&c)[0].status);}
 c.values.texts.remove("junction_evidence");println!("{:?}",junction::JunctionCases::evaluate(&e,AnnexChoice::De,&c)[0].status);
 c.values.texts.insert("junction_evidence".into(),"calculation".into());c.values.texts.insert("junction_scope".into(),"unknown".into());println!("{:?}",junction::JunctionCases::evaluate(&e,AnnexChoice::De,&c)[0].status);
 c.values.texts.insert("junction_scope".into(),"residential".into());c.values.numbers.insert("junction_theta_e".into(),20.0);println!("{:?}",junction::JunctionCases::evaluate(&e,AnnexChoice::De,&c)[0].status);
 c.values.numbers.insert("junction_theta_e".into(),-5.0);c.values.numbers.insert("junction_theta_si".into(),f64::NAN);println!("{:?}",junction::JunctionCases::evaluate(&e,AnnexChoice::De,&c)[0].status);
}
'''
cases = ','.join(f'("{method}","{key}",{float(row[field])!r})' for row in rows for method,key,field in [('factor','junction_factor','factor'),('temperature','junction_theta_si','temperature')])
program = stub.replace('SOURCE', source.as_posix()).replace('CASES', '['+cases+']')
with tempfile.TemporaryDirectory(dir=generated) as output:
    gen = pathlib.Path(output)
    binary = gen / 'witness.exe'
    (gen/'witness.rs').write_text(program, encoding='utf-8')
    subprocess.run(witness_compiler(sys.argv[1:]) + ['--edition=2021', str(gen/'witness.rs'), '-o', str(binary)], check=True)
    actual = subprocess.check_output([str(binary)], text=True).splitlines()
expected = []
for row in rows:
    factor = sympy.Rational(str(row['factor']))
    temperature_factor = (sympy.Rational(str(row['temperature'])) + 5) / 25
    assert factor == temperature_factor
    expected.extend([
        'Pass' if factor >= sympy.Rational(7,10) else 'Fail',
        'Pass' if sympy.Rational(str(row['temperature'])) >= sympy.Rational(63,5) else 'Fail',
    ])
    assert expected[-2:] == [row['factorStatus'], row['temperatureStatus']]
expected.extend(['UnverifiedBasis'] * 4)
assert actual == expected, (actual, expected)
print('Production Rust and SymPy agree:', ', '.join(actual))
