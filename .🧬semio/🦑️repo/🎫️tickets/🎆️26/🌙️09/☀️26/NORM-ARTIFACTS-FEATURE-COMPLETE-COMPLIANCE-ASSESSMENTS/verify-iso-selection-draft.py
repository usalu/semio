"""🎯️ Compare the production selection draft parser with an independent Python oracle."""
from pathlib import Path
import json, math, re, subprocess, sys
root = next(p.parent for p in Path(__file__).resolve().parents if p.name == ".🧬semio")
source = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎯️selection-draft"
text = (source / "🦀️.rs").read_text()
body = text[text.index("pub(crate) fn resolve("):text.index("#[cfg(test)]")]
out = Path(__file__).parent / "🗑️generated/selection-draft"
out.mkdir(parents=True, exist_ok=True)
rust = r'''
#[derive(Debug)] enum ConstraintOperator { Equal, NotEqual, LessThan, GreaterThan }
#[derive(Debug)] enum CatalogueValue { Decimal { value: f64 } }
#[derive(Debug)] struct SelectionConstraint { id:String, property_id:String, operator:ConstraintOperator, value:CatalogueValue }
struct PropertyDefinition { id:String, data_type:String }
struct Catalogue { property_definitions:Vec<PropertyDefinition> }
struct SelectionRequest { constraints:Vec<SelectionConstraint> }
struct Iso16757Snapshot { catalogue:Catalogue, selection:SelectionRequest }
fn to_json_string(row:&SelectionConstraint)->String { format!("{}|{}|{:?}|{:?}",row.id,row.property_id,row.operator,row.value) }
''' + body + r'''
fn main(){ let s=std::env::args().nth(1).unwrap(); let d=Iso16757Snapshot{catalogue:Catalogue{property_definitions:vec![PropertyDefinition{id:"p".into(),data_type:"decimal".into()}]},selection:SelectionRequest{constraints:vec![]}};println!("{}",resolve(&d,&s).unwrap_or_default()); }
'''
path=out/"probe.rs";path.write_text(rust);binary=out/"probe"
subprocess.run([sys.argv[1],"-Awarnings","--edition=2021",str(path),"-o",str(binary)],check=True)
cases=json.loads((source/"cases.json").read_text())
labels=[("ID","ID"),("Property ID","Eigenschafts-ID"),("Operator","Operator"),("Value","Wert")]
operators={"equal","gleich","not equal","ungleich","less than","kleiner als","greater than","größer als"}
def oracle(text):
 lines=text.splitlines()
 if len(lines)!=4:return False
 values=[]
 for line, allowed in zip(lines,labels):
  a,sep,b=line.partition("=")
  if not sep or a.strip() not in allowed:return False
  values.append(b.strip())
 ident,prop,op,num=values
 if not ident or any(ord(c)<32 or ord(c)==127 for c in ident) or prop!="p" or op.lower() not in operators:return False
 try: n=float(num)
 except ValueError:return False
 return math.isfinite(n)
for case in cases:
 text=case["text"].replace("{property}","p")
 expected=oracle(text)
 assert expected==case["accepted"],case
 actual=subprocess.check_output([binary,text],text=True).strip()
 assert bool(actual)==expected,(case,actual)
 if actual:
  rows=[line.split("=",1)[1].strip() for line in text.splitlines()]
  op={"equal":"Equal","gleich":"Equal","not equal":"NotEqual","ungleich":"NotEqual","less than":"LessThan","kleiner als":"LessThan","greater than":"GreaterThan","größer als":"GreaterThan"}[rows[2].lower()]
  match=re.fullmatch(r"([^|]+)\|p\|([^|]+)\|Decimal \{ value: ([^}]+) \}",actual)
  assert match and match.group(1)==rows[0] and match.group(2)==op and float(match.group(3))==float(rows[3]),actual
print(f"{len(cases)} production parser cases agree with independent Python oracle")
