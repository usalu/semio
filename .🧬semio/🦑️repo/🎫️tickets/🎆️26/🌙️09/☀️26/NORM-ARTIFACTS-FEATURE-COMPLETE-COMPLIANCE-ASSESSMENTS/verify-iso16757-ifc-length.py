"""🏛️ Verify production IFC4 length-property records with IfcOpenShell."""
from pathlib import Path
import json, subprocess, sys
import ifcopenshell, ifcopenshell.validate
root=next(p.parent for p in Path(__file__).resolve().parents if p.name=='.🧬semio')
base=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🏛️ifc'
s=(base/'📋️properties.rs').read_text();chunk=s[s.index('pub(super) struct CatalogueProperties'):s.index('#[derive(semio_framework_value::RetireOwned)]\nenum ValueOrigin')];helper=s[s.index('fn dimensional_si'):s.index('#[cfg(test)]')]
cases=json.loads((base/'length-cases.json').read_text());out=Path(__file__).parent/'🗑️generated/ifc-length';out.mkdir(parents=True,exist_ok=True)
q=lambda value:json.dumps(value,ensure_ascii=False)
body=[]
for case in cases:
 dim={'length':'LENGTH','area':'LENGTH_2','volume':'LENGTH_3','mass':'MASS','time':'TIME','other':'DIMENSIONLESS'}[case['dimension']];v=case['value'];f=case['factor'];id=q(case['id'])
 body.append('''{let unit=CatalogueUnit{dimension:DimensionSignature::%s,si_factor:%s};let value=%s;let defs=vec![PropertyDefinition{names:Names{preferred:Name{text:"Length".into()}},unit:Some(unit),dictionary_property_id:None}];let mut map=BTreeMap::new();map.insert(%s.into(),0);let mut p=CatalogueProperties::from_index(map,None);let result=p.export_one(&mut builder,&defs,%s,&value);%s}'''%(dim,f,'CatalogueValue::Quantity{value:%s,unit:CatalogueUnit{dimension:DimensionSignature::%s,si_factor:%s}}'%(v,dim,f) if case['quantity'] else 'CatalogueValue::Decimal{value:%s}'%v,id,id,'assert!(result.is_err());' if case.get('error') else ('assert!(result.unwrap().is_none());' if case['expected'] is None else 'assert!(result.unwrap().is_some());')))
src=out/'probe.rs';src.write_text(r'''
use std::collections::BTreeMap;
#[derive(Clone,Copy,PartialEq)] struct DimensionSignature(i8);
impl DimensionSignature { const LENGTH:Self=Self(1);const LENGTH_2:Self=Self(2);const LENGTH_3:Self=Self(3);const DIMENSIONLESS:Self=Self(0);const MASS:Self=Self(4);const TIME:Self=Self(5); }
struct CatalogueUnit { dimension:DimensionSignature,si_factor:f64 }
#[allow(dead_code)] enum CatalogueValue { Boolean{value:bool},Integer{value:i64},Decimal{value:f64},Text{value:String},Identifier{value:String},Enumeration{value:String},Controlled{value:String},Quantity{value:f64,unit:CatalogueUnit} }
struct Name{text:String} struct Names{preferred:Name} struct PropertyDefinition{names:Names,unit:Option<CatalogueUnit>,dictionary_property_id:Option<String>}
#[derive(Debug)] enum IfcLibraryError{PropertyValue(String)}
const IFC_IDENTIFIER_BYTES:usize=1024;const IFC_TEXT_BYTES:usize=1024;
fn input_limit(_: &str,_:&str,_:usize)->Result<(),IfcLibraryError>{Ok(())}
#[derive(Clone)] enum V{Str(String),Unset,Derived,Ref(u64),Enum(String),Int(i64),Real(f64),Typed{name:String,items:Vec<V>},List(Vec<V>)}
fn label(s:&str)->Result<V,IfcLibraryError>{Ok(V::Str(s.into()))} fn refs<I:IntoIterator<Item=u64>>(ids:I)->V{V::List(ids.into_iter().map(V::Ref).collect())}
#[derive(Default)] struct Part21Builder{rows:Vec<(String,Vec<V>)>}
impl Part21Builder{fn alloc(&mut self,n:&str,v:Vec<V>)->u64{self.rows.push((n.into(),v));self.rows.len() as u64}}
fn render(v:&V)->String{match v{V::Str(s)=>format!("'{}'",s.replace("'","''")),V::Unset=>"$".into(),V::Derived=>"*".into(),V::Ref(n)=>format!("#{n}"),V::Enum(s)=>format!(".{s}."),V::Int(n)=>format!("{n}"),V::Real(n)=>format!("{n:.10}"),V::List(v)=>format!("({})",v.iter().map(render).collect::<Vec<_>>().join(",")),V::Typed{name,items}=>format!("{}({})",name,items.iter().map(render).collect::<Vec<_>>().join(","))}}
'''+chunk.replace('pub(super) ','')+helper+'''\nfn main(){let mut builder=Part21Builder::default();'''+''.join(body)+r'''for(i,(name,values))in builder.rows.iter().enumerate(){println!("#{}={}({});",i+1,name,values.iter().map(render).collect::<Vec<_>>().join(","));}}''')
subprocess.run([sys.argv[1],'-Awarnings','--edition=2021',str(src),'-o',str(out/'probe')],check=True)
records=subprocess.check_output([out/'probe'],text=True)
step=out/'length.ifc';step.write_text("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\nFILE_NAME('length.ifc','2026-01-01T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n"+records+"ENDSEC;\nEND-ISO-10303-21;\n")
model=ifcopenshell.open(str(step));result=ifcopenshell.validate.json_logger();ifcopenshell.validate.validate(model,result,express_rules=True);assert not result.statements,result.statements
actual={p.Name:p for p in model.by_type('IfcPropertySingleValue')}
for case in cases:
 if case.get('error') or case['expected'] is None: assert case['id'] not in actual;continue
 p=actual[case['id']];measure,unit_type,unit_name={'length':('IfcLengthMeasure','LENGTHUNIT','METRE'),'area':('IfcAreaMeasure','AREAUNIT','SQUARE_METRE'),'volume':('IfcVolumeMeasure','VOLUMEUNIT','CUBIC_METRE'),'mass':('IfcMassMeasure','MASSUNIT','GRAM'),'time':('IfcTimeMeasure','TIMEUNIT','SECOND')}[case['dimension']];assert p.NominalValue.is_a()==measure;assert abs(p.NominalValue.wrappedValue-case['expected'])<1e-12;assert p.Unit.is_a('IfcSIUnit') and p.Unit.UnitType==unit_type and p.Unit.Name==unit_name and p.Unit.Prefix==('KILO' if case['dimension']=='mass' else None)
roundtrip=out/'roundtrip.ifc';model.write(str(roundtrip));reread=ifcopenshell.open(str(roundtrip));assert len(reread.by_type('IfcPropertySingleValue'))==len(actual)
print(f'IfcOpenShell {ifcopenshell.version} independently validates and round-trips {len(actual)} production dimensional records')
