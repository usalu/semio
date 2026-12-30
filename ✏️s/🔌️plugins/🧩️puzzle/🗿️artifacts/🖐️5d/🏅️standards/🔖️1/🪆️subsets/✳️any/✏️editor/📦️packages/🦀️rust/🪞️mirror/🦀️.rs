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
pub use semio_s_artifact_puzzle_5d_mut_any_5::standards::v1::subsets::any::schema::play_snapshot;

                    pub use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records;
                    pub use semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::schema::snapshot;
                    pub use semio_s_artifact_puzzle_5d_mut_any_5::standards::v1::subsets::any::schema::mutations;
                }
            }
        }
    }
}
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod puzzle5d {
        #[path = "../../../🦀️.rs"]
                mod component;
        pub use component::*;

        pub use semio_s_artifact_puzzle_5d_mut_any_8::editor::puzzle5d::entities;
        pub use semio_s_artifact_puzzle_5d_tests::editor::puzzle5d::view;
        pub use semio_s_artifact_puzzle_5d_catalog::editor::puzzle5d::catalog;
        pub use semio_s_artifact_puzzle_5d_interaction::editor::puzzle5d::interaction;
        pub use semio_s_artifact_puzzle_5d_retained::editor::puzzle5d::retained;
        pub use semio_s_artifact_puzzle_5d_mut_any_6::editor::puzzle5d::gestures;
        pub use semio_s_artifact_puzzle_5d_retained::editor::puzzle5d::kit;
        pub use semio_s_artifact_puzzle_5d_dispatch::editor::puzzle5d::dispatch;
        #[path = "."]
        pub mod config {
            pub use semio_s_artifact_puzzle_5d_tests::editor::puzzle5d::config::*;
            pub use semio_s_artifact_puzzle_5d_document_records::editor::puzzle5d::config::schema;
        }
        pub use semio_s_artifact_puzzle_5d_tests::editor::puzzle5d::window;
        #[path = "."]
        pub mod presence {
            pub use semio_s_artifact_puzzle_5d_document_records::editor::puzzle5d::presence::*;
        }
        pub use semio_s_artifact_puzzle_5d_document_records::editor::puzzle5d::terminology;
        #[path = "."]
        pub mod precompute {
            pub use semio_s_artifact_puzzle_5d_catalog::editor::puzzle5d::precompute::*;
            pub use semio_s_artifact_puzzle_5d_interaction::editor::puzzle5d::precompute::fill;
            pub use semio_s_artifact_puzzle_5d_interaction::editor::puzzle5d::precompute::brush;
        }
        pub mod commands {
            pub use semio_s_artifact_puzzle_5d_dispatch::editor::puzzle5d::commands::*;
            pub use semio_s_artifact_puzzle_5d_tests::editor::puzzle5d::commands::export_snapshot;
        }
        #[path = "."]
        pub mod panels {
            pub use semio_s_artifact_puzzle_5d_dispatch_panels::editor::puzzle5d::panels::catalogue;
            pub use semio_s_artifact_puzzle_5d_dispatch_panels::editor::puzzle5d::panels::artifact;
            pub use semio_s_artifact_puzzle_5d_dispatch_panels::editor::puzzle5d::panels::inspection;
            pub use semio_s_artifact_puzzle_5d_dispatch_panels::editor::puzzle5d::panels::settings;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                pub use semio_s_artifact_puzzle_5d_interaction::editor::puzzle5d::modes::edit::*;
                pub use semio_s_artifact_puzzle_5d_catalog::editor::puzzle5d::modes::edit::tools;
                #[path = "."]
                pub mod windows {
                    #[path = "."]
                    pub mod board2d {
                        pub use semio_s_artifact_puzzle_5d_dispatch::editor::puzzle5d::modes::edit::windows::board2d::*;
                        #[path = "."]
                        pub mod actions {
                            pub use semio_s_artifact_puzzle_5d_document_records::editor::puzzle5d::modes::edit::windows::board2d::actions::apply_board_events;
                            pub use semio_s_artifact_puzzle_5d_document_records::editor::puzzle5d::modes::edit::windows::board2d::actions::set_camera;
                        }
                        #[path = "."]
                        pub mod utilities {
                            pub use semio_s_artifact_puzzle_5d_tests::editor::puzzle5d::modes::edit::windows::board2d::utilities::brush;
                            pub use semio_s_artifact_puzzle_5d_document_records::editor::puzzle5d::modes::edit::windows::board2d::utilities::select;
                        }
                    }
                    #[path = "."]
                    pub mod world3d {
                        pub use semio_s_artifact_puzzle_5d_interaction::editor::puzzle5d::modes::edit::windows::world3d::*;
                        #[path = "."]
                        pub mod actions {
                            pub use semio_s_artifact_puzzle_5d_document_records::editor::puzzle5d::modes::edit::windows::world3d::actions::rotate_selection;
                            pub use semio_s_artifact_puzzle_5d_kind_catalogs::editor::puzzle5d::modes::edit::windows::world3d::actions::scale_selection;
                            pub use semio_s_artifact_puzzle_5d_kind_catalogs::editor::puzzle5d::modes::edit::windows::world3d::actions::set_camera;
                            pub use semio_s_artifact_puzzle_5d_kind_catalogs::editor::puzzle5d::modes::edit::windows::world3d::actions::translate_selection;
                            pub use semio_s_artifact_puzzle_5d_kind_catalogs::editor::puzzle5d::modes::edit::windows::world3d::actions::world_relocate;
                        }
                        #[path = "."]
                        pub mod utilities {
                            pub use semio_s_artifact_puzzle_5d_catalog::editor::puzzle5d::modes::edit::windows::world3d::utilities::transform;
                            pub use semio_s_artifact_puzzle_5d_kind_catalogs::editor::puzzle5d::modes::edit::windows::world3d::utilities::world_relocate;
                            pub use semio_s_artifact_puzzle_5d_tests::editor::puzzle5d::modes::edit::windows::world3d::utilities::volume_brush;
                        }
                    }
                }
            }
        }
    }
}
