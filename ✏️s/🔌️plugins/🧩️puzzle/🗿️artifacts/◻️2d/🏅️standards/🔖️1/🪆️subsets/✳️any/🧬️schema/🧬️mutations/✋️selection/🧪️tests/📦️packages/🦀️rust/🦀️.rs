//! 🧪️ selection transform tests of `semio-s-artifact-puzzle-2d` — a path-preserving carve of the artifact root mounts.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;

#[cfg(test)]
pub use crate::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;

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
                    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::records;
                    pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot;
                    pub use semio_s_artifact_puzzle_2d_diff::standards::v1::subsets::any::schema::diff;
                    #[path = "."]
                    pub mod mutations {
                        pub use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::mutations::*;
                        #[path = "."]
                        pub mod drag_selection {
                            #[cfg(test)]
                            #[path = "../../../✋️drag-selection/🧪️tests/⏸️keeps-a-zero-offset/🦀️.rs"]
                            pub mod tests_keeps_a_zero_offset;
                        }
                        #[path = "."]
                        pub mod rotate_selection {
                            #[cfg(test)]
                            #[path = "../../../🔄️rotate-selection/🧪️tests/🧱️repeated-targets/🦀️.rs"]
                            pub mod tests_repeated_targets;
                            #[cfg(test)]
                            #[path = "../../../🔄️rotate-selection/🧪️tests/🔄️turns-two-nodes/🦀️.rs"]
                            pub mod tests_turns_two_nodes;
                            #[cfg(test)]
                            #[path = "../../../🔄️rotate-selection/🧪️tests/🎯️skips-the-region/🦀️.rs"]
                            pub mod tests_skips_the_region;
                            #[cfg(test)]
                            #[path = "../../../🔄️rotate-selection/🧪️tests/⚠️skips-locked-ghost/🦀️.rs"]
                            pub mod tests_skips_locked_ghost;
                            #[cfg(test)]
                            #[path = "../../../🔄️rotate-selection/🧪️tests/🚫️rejects-ghosts/🦀️.rs"]
                            pub mod tests_rejects_ghosts;
                            #[cfg(test)]
                            #[path = "../../../🔄️rotate-selection/🧪️tests/⏸️keeps-a-zero-angle/🦀️.rs"]
                            pub mod tests_keeps_a_zero_angle;
                        }
                        #[path = "."]
                        pub mod scale_selection {
                            #[cfg(test)]
                            #[path = "../../../🔍️scale-selection/🧪️tests/⛔️negative-factor/🦀️.rs"]
                            pub mod tests_negative_factor;
                            #[cfg(test)]
                            #[path = "../../../🔍️scale-selection/🧪️tests/🧱️zero-factor/🦀️.rs"]
                            pub mod tests_zero_factor;
                            #[cfg(test)]
                            #[path = "../../../🔍️scale-selection/🧪️tests/🔍️doubles-two-nodes/🦀️.rs"]
                            pub mod tests_doubles_two_nodes;
                            #[cfg(test)]
                            #[path = "../../../🔍️scale-selection/🧪️tests/🎯️halves-node-region/🦀️.rs"]
                            pub mod tests_halves_node_region;
                            #[cfg(test)]
                            #[path = "../../../🔍️scale-selection/🧪️tests/⚠️skips-locked-ghost/🦀️.rs"]
                            pub mod tests_skips_locked_ghost;
                            #[cfg(test)]
                            #[path = "../../../🔍️scale-selection/🧪️tests/🚫️rejects-ghosts/🦀️.rs"]
                            pub mod tests_rejects_ghosts;
                            #[cfg(test)]
                            #[path = "../../../🔍️scale-selection/🧪️tests/⏸️keeps-a-unit-factor/🦀️.rs"]
                            pub mod tests_keeps_a_unit_factor;
                        }
                    }
                }
            }
        }
    }
}
