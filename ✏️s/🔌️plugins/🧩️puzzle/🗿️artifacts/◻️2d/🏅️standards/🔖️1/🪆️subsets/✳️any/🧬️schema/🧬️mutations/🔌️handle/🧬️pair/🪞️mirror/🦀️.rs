//! 🪞️ Path-preserving facade for the original mutation pair.
#[path="."] pub mod standards {
 #[path="."] pub mod v1 {
  #[path="."] pub mod subsets {
   #[path="."] pub mod any {
    #[path="."] pub mod schema {
     pub use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::diff;
     pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::records;
     #[path="."] pub mod mutations {
      pub use semio_s_artifact_puzzle_2d_mut_any_2::standards::v1::subsets::any::schema::mutations::{change_edge_locked,change_edge_visible};
      pub use semio_s_artifact_puzzle_2d_mut_any_4::standards::v1::subsets::any::schema::mutations::connect_handles;
      #[path="."] pub mod add_node_handle {
       #[path="../../➕add-node-handle/🦀️.rs"] mod component; pub use component::*;
       #[path="../../➕add-node-handle/🔺️diff/🦀️.rs"] pub mod diff;
       #[path="../../➕add-node-handle/↩️inverse/🦀️.rs"] pub mod inverse;
      }
      #[path="."] pub mod remove_node_handle {
       #[path="../../➖remove-node-handle/🦀️.rs"] mod component; pub use component::*;
       #[path="../../➖remove-node-handle/🔺️diff/🦀️.rs"] pub mod diff;
       #[path="../../➖remove-node-handle/↩️inverse/🦀️.rs"] pub mod inverse;
      }
     }
    }
   }
  }
 }
}
