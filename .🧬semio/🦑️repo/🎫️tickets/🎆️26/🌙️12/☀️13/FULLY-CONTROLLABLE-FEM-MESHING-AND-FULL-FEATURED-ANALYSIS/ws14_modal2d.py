import sys,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from ws14_edit import edit
p="✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/⚙️engine/◻️2d/🎵️modal-buckling/🦀️.rs"
sup="    let supports: Vec<Support> = doc.supports.iter().map(|s| Support { node_id: s.node_id.clone(), fixed: s.fixed.iter().map(|d| (*d).into()).collect() }).collect();\n"
new="    let supports = resolve_supports(doc, &regions, &mut elements)?;\n"
edit(p,[
("use crate::fem2d_engine::meshing::build_nodes_and_elements;\n","use crate::fem2d_engine::meshing::build_nodes_and_elements;\nuse crate::fem2d_engine::meshing::resolve_supports;\n"),
("    let (nodes, elements, _regions) = build_nodes_and_elements(doc)?;\n"+sup+"    let model = semio_s_fem_analyses_model::AnalysisModel { nodes, elements, supports };\n    semio_s_fem_analyses::modal(","    let (nodes, mut elements, regions) = build_nodes_and_elements(doc)?;\n"+new+"    let model = semio_s_fem_analyses_model::AnalysisModel { nodes, elements, supports };\n    semio_s_fem_analyses::modal("),
("    let (nodes, elements, _regions) = build_nodes_and_elements(doc)?;\n    let order = mode_dof_order(&nodes, &elements);\n"+sup,"    let (nodes, mut elements, regions) = build_nodes_and_elements(doc)?;\n"+new+"    let order = mode_dof_order(&nodes, &elements);\n"),
("    let (nodes, elements, regions) = build_nodes_and_elements(doc)?;\n"+sup+"    let load_case","    let (nodes, mut elements, regions) = build_nodes_and_elements(doc)?;\n"+new+"    let load_case"),
])
