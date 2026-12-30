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
                    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::records;
                    pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::lookup;
                    #[cfg(any(test, feature = "testkit"))]
                    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::testkit;
                    #[path = "."]
                    pub mod snapshot {
                        pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot::*;
                        pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot::*;
                    }
                    pub use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::diff;
                    #[path = "."]
                    pub mod preparation {
                        #[path = "."]
                        pub mod connect_handles_preparation {
                            #[path = "../../../../../../🧬️mutations/🔌️handle/🪢️connect-handles/🎮️prepare/🪢️edge/🦀️.rs"]
                            pub mod edge;
                        }
                        #[path = "../../../../../../🧬️mutations/🏷️literal-id-inverse/🦀️.rs"]
                        pub mod literal_id_inverse;
                        #[path = "../../../../../../🧬️mutations/🟢️node/🌱create-node/🎮️prepare/🦀️.rs"]
                        pub mod create_node_preparation;
                        #[path = "../../../../../../🧬️mutations/🟢️node/🗑️delete-node/🎮️prepare/🦀️.rs"]
                        pub mod delete_node_preparation;
                        pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::preparation::native_preparation_child;
                    }
                    pub use semio_s_artifact_puzzle_2d_mutation_core::standards::v1::subsets::any::schema::mutations;
                }
                pub use semio_s_artifact_puzzle_2d_mutation_core::standards::v1::subsets::any::io;
            }
        }
    }
}
