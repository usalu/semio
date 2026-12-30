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
                    pub use semio_s_artifact_forms_forms_schema::standards::v1::subsets::any::schema::*;
                    pub use semio_s_artifact_forms_forms_definition::standards::v1::subsets::any::schema::definition;
                    pub use semio_s_artifact_forms_forms_definition::standards::v1::subsets::any::schema::response;
                    pub use semio_s_artifact_forms_forms_snapshot::standards::v1::subsets::any::schema::snapshot;
                    #[path = "."]
                    pub mod mutations {
                        pub use semio_s_artifact_forms_forms_mutations::standards::v1::subsets::any::schema::mutations::*;
                        #[path = "."]
                        pub mod discard_response {
                            pub use semio_s_artifact_forms_forms_mutations::standards::v1::subsets::any::schema::mutations::discard_response::mutation;
                        }
                        #[path = "."]
                        pub mod commit_response {
                            pub use semio_s_artifact_forms_forms_mutations::standards::v1::subsets::any::schema::mutations::commit_response::mutation;
                        }
                        #[path = "."]
                        pub mod move_block_to_step {
                            pub use semio_s_artifact_forms_forms_diff::standards::v1::subsets::any::schema::mutations::move_block_to_step::mutation;
                        }
                        #[path = "."]
                        pub mod reorder_step {
                            pub use semio_s_artifact_forms_forms_diff::standards::v1::subsets::any::schema::mutations::reorder_step::mutation;
                        }
                        #[path = "."]
                        pub mod create_block {
                            pub use semio_s_artifact_forms_forms_inferences::standards::v1::subsets::any::schema::mutations::create_block::mutation;
                        }
                        #[path = "."]
                        pub mod create_step {
                            pub use semio_s_artifact_forms_forms_inferences::standards::v1::subsets::any::schema::mutations::create_step::mutation;
                        }
                        #[path = "."]
                        pub mod delete_block {
                            pub use semio_s_artifact_forms_forms_inferences::standards::v1::subsets::any::schema::mutations::delete_block::mutation;
                        }
                        #[path = "."]
                        pub mod delete_step {
                            pub use semio_s_artifact_forms_forms_inferences::standards::v1::subsets::any::schema::mutations::delete_step::mutation;
                        }
                        #[path = "."]
                        pub mod change_form_title {
                            pub use semio_s_artifact_forms_forms_diff::standards::v1::subsets::any::schema::mutations::change_form_title::mutation;
                        }
                        #[path = "."]
                        pub mod change_step_description {
                            pub use semio_s_artifact_forms_forms_inferences::standards::v1::subsets::any::schema::mutations::change_step_description::mutation;
                        }
                        #[path = "."]
                        pub mod rename_step {
                            pub use semio_s_artifact_forms_forms_inferences::standards::v1::subsets::any::schema::mutations::rename_step::mutation;
                        }
                    }
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod text {
                        #[path = "."]
                        pub mod snapshot {
                            pub use semio_s_artifact_forms_forms_snapshot::standards::v1::subsets::any::io::text::snapshot::*;
                            #[path = "."]
                            pub mod response {
                                pub use semio_s_artifact_forms_forms_definition::standards::v1::subsets::any::io::text::snapshot::response::export;
                            }
                        }
                    }
                }
            }
        }
    }
}
pub use semio_s_artifact_forms_forms_mutations::op;
pub use semio_s_artifact_forms_forms_definition::examples;
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod forms {
        #[path = "."]
        pub mod questions {
            pub use semio_s_artifact_forms_forms_questions::editor::forms::questions::*;
            pub use semio_s_artifact_forms_forms_diff::editor::forms::questions::visibility;
            pub use semio_s_artifact_forms_forms_tests_3::editor::forms::questions::placement;
        }
        pub use semio_s_artifact_forms_forms_tests::editor::forms::support;
        #[path = "."]
        pub mod commands {
            #[path = "../../../🦀️.rs"]
            pub mod import_form;
            #[path = "../../../../☑️apply-import/🦀️.rs"]
            pub mod apply_import;
            #[path = "../../../../✖️cancel-import/🦀️.rs"]
            pub mod cancel_import;
            #[path = "../../../../🔗️open-shared-link/🦀️.rs"]
            pub mod open_shared_link;
            #[path = "../../../../📤️export-snapshot/🦀️.rs"]
            pub mod export_snapshot;
            #[path = "../../../../📤️export-responses/🦀️.rs"]
            pub mod export_responses;
            #[path = "../../../../📤️export-table/🦀️.rs"]
            pub mod export_table;
            #[path = "../../../../📥️import-table-request/🦀️.rs"]
            pub mod import_table_request;
            #[path = "../../../../🖊️open-fill/🦀️.rs"]
            pub mod open_fill;
            #[path = "../../../../🌐️open-thanks-link/🦀️.rs"]
            pub mod open_thanks_link;
            #[path = "../../../../📥️import-table-file/🦀️.rs"]
            pub mod import_table_file;
            #[path = "../../../../↩️discard-response/🦀️.rs"]
            pub mod discard_response;
            #[path = "../../../../🔎️show-responses/🦀️.rs"]
            pub mod show_responses;
            #[path = "../../../../🔣️set-spec-json/🦀️.rs"]
            pub mod set_spec_json;
            #[path = "../../../../📥️set-active-example/🦀️.rs"]
            pub mod set_active_example;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod blueprint {
                #[path = "."]
                pub mod windows {
                    pub use semio_s_artifact_forms_forms_tests_2::editor::forms::modes::blueprint::windows::try_wizard;
                }
            }
        }
    }
}
