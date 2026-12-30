import json,subprocess
from pathlib import Path
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📅️iso-date');ticket=Path(__file__).parent
source=(base/'🦀️.rs').read_text().split('\n#[cfg(test)]')[0];cases=json.loads((base/'🧪️tests/cases.json').read_text())['cases'];tests=[]
for case in cases:
 text=json.dumps(case['text'],ensure_ascii=False)
 if 'error' in case:
  error='Invalid' if case['error']=='invalid' else 'Unsupported';tests.append(f'assert_eq!(parse_xlsx_iso_date({text}).unwrap_err(),XlsxIsoDateError::{error});')
 else:
  kind={'date':'Date(_)','datetime':'DateTime{..}','time':'Time(_)'}[case['kind']]
  tests.append(f'{{let value=parse_xlsx_iso_date({text}).unwrap();assert!(matches!(value,XlsxIsoValue::{kind}));assert!((value.serial(XlsxIsoEpoch::Calendar1900)-{case["serial1900"]!r}f64).abs()<1e-10);assert!((value.serial(XlsxIsoEpoch::Calendar1904)-{case["serial1904"]!r}f64).abs()<1e-10);}}')
extra='''#[test]fn precision_and_bounded_input(){let value=parse_xlsx_iso_date("23:59:59.123456789").unwrap();assert!(matches!(value,XlsxIsoValue::Time(time) if time.fields()==(23,59,59,123456789)));assert_eq!(parse_xlsx_iso_date(&"0".repeat(1_000_000)).unwrap_err(),XlsxIsoDateError::Unsupported);}'''
text=source+'\n#[test]fn neutral_cases(){'+''.join(tests)+'}\n'+extra;out=ticket/'🗑️generated/iso-date-codec-native';r=subprocess.run(['rustc','--crate-name','iso_date_codec','--edition','2021','--test','-','-o',str(out)],input=text,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
