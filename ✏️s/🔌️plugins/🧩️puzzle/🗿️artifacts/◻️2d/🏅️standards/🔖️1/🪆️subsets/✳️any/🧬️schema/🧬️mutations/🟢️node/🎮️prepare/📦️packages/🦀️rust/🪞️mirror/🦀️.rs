//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod schema {
                    pub use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::*;
                    pub use semio_s_artifact_puzzle_2d_diff::standards::v1::subsets::any::schema::diff;
                    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::records;
                    pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::lookup;
                    #[cfg(any(test, feature = "testkit"))]
                    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::testkit;
                    pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot;
                    pub use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::mutations;
                    #[path = "."]
                    pub mod preparation {
                        pub use semio_s_artifact_puzzle_2d_literal_id_inverse::standards::v1::subsets::any::schema::preparation::literal_id_inverse;
                        #[path = "../../../../🌱create-node/🎮️prepare/🦀️.rs"]
                        pub mod create_node_preparation;
                        #[path = "../../../../🗑️delete-node/🎮️prepare/🦀️.rs"]
                        pub mod delete_node_preparation;
                        pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::preparation::native_preparation_child;
                    }
                }
            }
        }
    }
}
