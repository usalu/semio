//! 📝️ The authored opcode owner preserves the neutral text vocabulary.
use crate::standards::v1::subsets::any::io::text::mutations;
#[test]
fn text_opcodes_match_neutral_fixture() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let actual=[
  ("create_rule_node",mutations::create_rule_node::TEXT_OPCODE),
  ("change_rule_node",mutations::change_rule_node::TEXT_OPCODE),
  ("delete_rule_node",mutations::delete_rule_node::TEXT_OPCODE),
  ("create_rule_edge",mutations::create_rule_edge::TEXT_OPCODE),
  ("change_rule_edge",mutations::change_rule_edge::TEXT_OPCODE),
  ("delete_rule_edge",mutations::delete_rule_edge::TEXT_OPCODE),
  ("rename_rule_variable",mutations::rename_rule_variable::TEXT_OPCODE),
  ("edit_condition",mutations::edit_condition::TEXT_OPCODE),
  ("set_assignment",mutations::set_assignment::TEXT_OPCODE),
  ("remove_assignment",mutations::remove_assignment::TEXT_OPCODE),
  ("set_parameter_spec",mutations::set_parameter_spec::TEXT_OPCODE),
  ("remove_parameter_spec",mutations::remove_parameter_spec::TEXT_OPCODE),
  ("change_strategy",mutations::change_strategy::TEXT_OPCODE),
  ("change_rule_layout_point",mutations::change_rule_layout_point::TEXT_OPCODE),
  ("drag_rule_nodes",mutations::drag_rule_nodes::TEXT_OPCODE),
  ("edit_working_graph",mutations::edit_working_graph::TEXT_OPCODE),
  ("remove_rule_layout_point",mutations::remove_rule_layout_point::TEXT_OPCODE),
  ("change_parameter_binding",mutations::change_parameter_binding::TEXT_OPCODE),
  ("remove_parameter_binding",mutations::remove_parameter_binding::TEXT_OPCODE),
  ("set_rule_layout_points",mutations::set_rule_layout_points::TEXT_OPCODE),
 ];
 let rows=fixture["opcodes"].as_array().unwrap();
 assert_eq!(rows.len(),actual.len());
 for ((name,opcode),row) in actual.into_iter().zip(rows) {
  assert_eq!(name,row["module"].as_str().unwrap());
  assert_eq!(opcode,row["opcode"].as_str().unwrap());
 }
}
