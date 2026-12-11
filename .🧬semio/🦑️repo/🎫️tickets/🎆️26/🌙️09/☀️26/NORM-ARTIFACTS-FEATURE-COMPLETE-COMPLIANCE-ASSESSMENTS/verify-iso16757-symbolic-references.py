from pathlib import Path
import itertools, json, math, subprocess
import numpy as np

root = next(p.parent for p in Path(__file__).resolve().parents if p.name == '.🧬semio')
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any'
fixture = json.loads((base / '🧬️schema/💡️inferences/⚖️checks/🔄️part5/📏️symbolic-plane/🧪️.json').read_text())
cases = [x for x in fixture if x['id'].startswith('reference-') or x['id'] == 'unresolved']
imports = json.loads((base / '✏️editor/📐️symbolic-draft/cases.json').read_text())
cases.extend({'id': 'import-' + entry['id'], 'geometry': entry['value'], 'expected': entry['status']} for entry in imports if entry['status'] in ('Pass', 'Fail', 'UnverifiedBasis'))
source = base / '🧬️schema/📸️snapshot/📐️part-2-geometry/🧊️solid-volume/🦀️.rs'
out = Path(__file__).parent / '🗑️generated'
out.mkdir(exist_ok=True)
def array(a): return '[' + ','.join(repr(float(x)) for x in a) + ']'
def node(n):
    if n['node'] == 'primitive':
        pairs = ','.join('(%s.to_string(),%s)' % (json.dumps(k), repr(float(v))) for k,v in n['parameters'].items())
        return 'GeometryNode::Primitive{kind:%s.to_string(),parameters:IdMap::from([%s])}' % (json.dumps(n['kind']), pairs)
    if n['node'] == 'reference': return 'GeometryNode::Reference{geometry_id:%s.to_string()}' % json.dumps(n['geometryId'])
    if n['node'] == 'transform': return 'GeometryNode::Transform{translation:%s,rotation_deg:%s,child:Box::new(%s)}' % (array(n['translation']), array(n['rotationDeg']), node(n['child']))
    raise ValueError(n)
lines = []
for case in cases:
    lines.append('let mut catalogue = GeometryCatalogue::default();')
    if 'target' in case:
        lines.append('catalogue.objects.insert("target".into(), GeometryObject{shape:Some(%s),parameter_bindings:%s});' % (node(case['target']), 'IdMap::from([("depth".into(),"variable".into())])' if case.get('targetBound') else 'IdMap::new()'))
    lines.append('println!("{:?}", solid::static_symbolic_xy(&%s, &catalogue));' % node(case['geometry']))
harness = out / 'iso-symbolic-references.rs'
harness.write_text('''#![allow(dead_code)]
use std::collections::BTreeMap;
pub type IdMap<T> = BTreeMap<String,T>;
#[derive(Clone,Copy,Debug)] pub enum BooleanOperator {Union,Intersection,Difference}
pub enum GeometryNode { Primitive{kind:String,parameters:IdMap<f64>}, Transform{translation:[f64;3],rotation_deg:[f64;3],child:Box<GeometryNode>}, Boolean{operator:BooleanOperator,children:Vec<GeometryNode>}, Reference{geometry_id:String} }
pub struct GeometryObject { pub shape:Option<GeometryNode>, pub parameter_bindings:IdMap<String> }
#[derive(Default)] pub struct GeometryCatalogue { pub objects:IdMap<GeometryObject> }
#[derive(Clone,Copy)] pub struct BoundingBox {pub min:[f64;3],pub max:[f64;3]}
#[path = %s] mod solid;
fn main(){%s}
''' % (json.dumps(str(source), ensure_ascii=False), '\n'.join(lines)))
subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021',str(harness),'-o',str(out/'iso-symbolic-references')],check=True)
actual = subprocess.check_output([str(out/'iso-symbolic-references')],text=True).splitlines()
def oracle(case):
    transform = np.eye(4)
    n = case['geometry']
    seen = set()
    while True:
        if n['node'] == 'reference':
            target = n['geometryId']
            if target != 'target' or 'target' not in case or target in seen or case.get('targetBound'): return 'UnverifiedBasis'
            seen.add(target); n = case['target']
        elif n['node'] == 'transform':
            a,b,c = np.deg2rad(n['rotationDeg'])
            rx=np.array([[1,0,0],[0,np.cos(a),-np.sin(a)],[0,np.sin(a),np.cos(a)]])
            ry=np.array([[np.cos(b),0,np.sin(b)],[0,1,0],[-np.sin(b),0,np.cos(b)]])
            rz=np.array([[np.cos(c),-np.sin(c),0],[np.sin(c),np.cos(c),0],[0,0,1]])
            frame=np.eye(4); frame[:3,:3]=rz@ry@rx; frame[:3,3]=n['translation']; transform=transform@frame; n=n['child']
        else:
            dims=[n['parameters'][k] for k in ('width','height','depth')]
            vertices=np.array([[*v,1] for v in itertools.product(*[(0,d) for d in dims])])
            return 'Pass' if np.max(np.abs((transform@vertices.T)[2])) <= 1e-12 else 'Fail'
for case, value in zip(cases,actual):
    result={'Some(true)':'Pass','Some(false)':'Fail','None':'UnverifiedBasis'}[value]
    assert result == oracle(case) == case['expected'], (case['id'], result, oracle(case))
assert len(actual)==len(cases)
print(f'{len(cases)} Rust reference cases agree with NumPy geometry')
