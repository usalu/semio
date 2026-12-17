import sys,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from ws14_edit import edit
D="✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧬️schema/🔺️diff/"
ATTR='#[value(skip_serializing_if = "Option::is_none", deserialize_with = "protocol::list_delta::supplied_value", deserialize_controlled_with = "protocol::list_delta::supplied_value_controlled", default_controlled = "protocol::list_delta::supplied_value_default", retire_with = "protocol::list_delta::supplied_value_retire")]'
edit(D+"🦀️.rs",[
("    pub spring_rz: Option<f64>,\n}\nimpl RowPatch<FemSupport> for Fem2dSupportPatch {",
 f"    pub spring_rz: Option<f64>,\n    {ATTR}\n    pub edge_region_id: Option<String>,\n    {ATTR}\n    pub edge_index: Option<usize>,\n    {ATTR}\n    pub edge_end_node_id: Option<String>,\n}}\nimpl RowPatch<FemSupport> for Fem2dSupportPatch {{"),
("        if let Some(value) = self.spring_rz { row.spring.rz = value; }\n        Ok(())",
 "        if let Some(value) = self.spring_rz { row.spring.rz = value; }\n        if let Some(value) = &self.edge_region_id { row.edge.region_id = value.clone(); }\n        if let Some(value) = self.edge_index { row.edge.index = value; }\n        if let Some(value) = &self.edge_end_node_id { row.edge.end_node_id = value.clone(); }\n        Ok(())"),
("        self.spring_rz = later.spring_rz.or(self.spring_rz);\n",
 "        self.spring_rz = later.spring_rz.or(self.spring_rz);\n        self.edge_region_id = later.edge_region_id.or_else(|| self.edge_region_id.take());\n        self.edge_index = later.edge_index.or(self.edge_index);\n        self.edge_end_node_id = later.edge_end_node_id.or_else(|| self.edge_end_node_id.take());\n"),
("spring_rz: self.spring_rz.map(|_| row.spring.rz) } }\n    fn is_empty(&self) -> bool { self.node_id.is_none() && self.fixed.is_none() && self.tx.is_none() && self.ty.is_none() && self.rz.is_none() && self.spring_tx.is_none() && self.spring_ty.is_none() && self.spring_rz.is_none() }",
 "spring_rz: self.spring_rz.map(|_| row.spring.rz), edge_region_id: self.edge_region_id.as_ref().map(|_| row.edge.region_id.clone()), edge_index: self.edge_index.map(|_| row.edge.index), edge_end_node_id: self.edge_end_node_id.as_ref().map(|_| row.edge.end_node_id.clone()) } }\n    fn is_empty(&self) -> bool { self.node_id.is_none() && self.fixed.is_none() && self.tx.is_none() && self.ty.is_none() && self.rz.is_none() && self.spring_tx.is_none() && self.spring_ty.is_none() && self.spring_rz.is_none() && self.edge_region_id.is_none() && self.edge_index.is_none() && self.edge_end_node_id.is_none() }"),
("spring_ty: Some(row.spring.ty), spring_rz: Some(row.spring.rz), ..Default::default() } }","spring_ty: Some(row.spring.ty), spring_rz: Some(row.spring.rz), edge_region_id: Some(row.edge.region_id.clone()), edge_index: Some(row.edge.index), edge_end_node_id: Some(row.edge.end_node_id.clone()), ..Default::default() } }"),
("rz: self.spring_rz.unwrap_or(base.spring.rz) }, edge: base.edge.clone() } }","rz: self.spring_rz.unwrap_or(base.spring.rz) }, edge: semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupportEdge { region_id: self.edge_region_id.clone().unwrap_or_else(|| base.edge.region_id.clone()), index: self.edge_index.unwrap_or(base.edge.index), end_node_id: self.edge_end_node_id.clone().unwrap_or_else(|| base.edge.end_node_id.clone()) } } }"),
])
