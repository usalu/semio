//! 📝️ Authored rewriting mutation text opcodes.

#[path = "."]
pub mod standards {
 #[path = "."]
 pub mod v1 {
  #[path = "."]
  pub mod subsets {
   #[path = "."]
   pub mod any {
    #[path = "."]
    pub mod io {
     #[path = "."]
     pub mod text {
      #[path = "."]
      pub mod mutations {
       #[path = "../../🟢️create-rule-node/🦀️.rs"]
       pub mod create_rule_node;
       #[path = "../../🔵️change-rule-node/🦀️.rs"]
       pub mod change_rule_node;
       #[path = "../../🔴️delete-rule-node/🦀️.rs"]
       pub mod delete_rule_node;
       #[path = "../../🔗️create-rule-edge/🦀️.rs"]
       pub mod create_rule_edge;
       #[path = "../../🪢️change-rule-edge/🦀️.rs"]
       pub mod change_rule_edge;
       #[path = "../../✂️delete-rule-edge/🦀️.rs"]
       pub mod delete_rule_edge;
       #[path = "../../🏷️rename-rule-variable/🦀️.rs"]
       pub mod rename_rule_variable;
       #[path = "../../❓️edit-condition/🦀️.rs"]
       pub mod edit_condition;
       #[path = "../../📝️set-assignment/🦀️.rs"]
       pub mod set_assignment;
       #[path = "../../🧽️remove-assignment/🦀️.rs"]
       pub mod remove_assignment;
       #[path = "../../🎛️set-parameter-spec/🦀️.rs"]
       pub mod set_parameter_spec;
       #[path = "../../🗜️remove-parameter-spec/🦀️.rs"]
       pub mod remove_parameter_spec;
       #[path = "../../♟️change-strategy/🦀️.rs"]
       pub mod change_strategy;
       #[path = "../../📐️change-rule-layout-point/🦀️.rs"]
       pub mod change_rule_layout_point;
       #[path = "../../🫳️drag-rule-nodes/🦀️.rs"]
       pub mod drag_rule_nodes;
       #[path = "../../🖼️edit-working-graph/🦀️.rs"]
       pub mod edit_working_graph;
       #[path = "../../🗑️remove-rule-layout-point/🦀️.rs"]
       pub mod remove_rule_layout_point;
       #[path = "../../🔧️change-parameter-binding/🦀️.rs"]
       pub mod change_parameter_binding;
       #[path = "../../🧹️remove-parameter-binding/🦀️.rs"]
       pub mod remove_parameter_binding;
       #[path = "../../📍️set-rule-layout-points/🦀️.rs"]
       pub mod set_rule_layout_points;
      }
     }
    }
   }
  }
 }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
