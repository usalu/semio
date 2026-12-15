import sys,os,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from ws14_edit import edit
E="✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/⚙️engine/◻️2d/"
old="doc.supports.iter().map(|s| Support { node_id: s.node_id.clone(), fixed: s.fixed.iter().map(|d| (*d).into()).collect() }).collect();"
for rel in ["🦀️.rs","🎵️modal-buckling/🦀️.rs"]:
    p=E+rel
    s=open(p,encoding="utf8",newline="").read()
    print(rel,s.count(old))
# lib
edit(E+"🦀️.rs",[
("""use crate::fem2d_engine::meshing::build_nodes_and_elements;
""","""use crate::fem2d_engine::meshing::build_nodes_and_elements;
use crate::fem2d_engine::meshing::resolve_supports;
"""),
("""    let (nodes, elements, regions) = build_nodes_and_elements(doc)?;
    let supports: Vec<Support> = doc.supports.iter().map(|s| Support { node_id: s.node_id.clone(), fixed: s.fixed.iter().map(|d| (*d).into()).collect() }).collect();

    let crate::fem2d_engine::meshing::TranslatedLoads { mut nodal_loads""","""    let (nodes, mut elements, regions) = build_nodes_and_elements(doc)?;
    let supports = resolve_supports(doc, &regions, &mut elements)?;

    let crate::fem2d_engine::meshing::TranslatedLoads { mut nodal_loads"""),
("""    let (nodes, elements, regions) = build_nodes_and_elements(doc)?;
    let supports: Vec<Support> = doc.supports.iter().map(|s| Support { node_id: s.node_id.clone(), fixed: s.fixed.iter().map(|d| (*d).into()).collect() }).collect();
    let model = semio_s_fem_analyses_model::AnalysisModel { nodes, elements, supports };

    let mut cases""","""    let (nodes, mut elements, regions) = build_nodes_and_elements(doc)?;
    let supports = resolve_supports(doc, &regions, &mut elements)?;
    let model = semio_s_fem_analyses_model::AnalysisModel { nodes, elements, supports };

    let mut cases"""),
])
