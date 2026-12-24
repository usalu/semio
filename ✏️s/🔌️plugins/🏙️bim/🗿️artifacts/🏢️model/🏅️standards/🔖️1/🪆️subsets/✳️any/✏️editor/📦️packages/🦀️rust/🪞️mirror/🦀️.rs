//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.



#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod bim {
        #[path = "../../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "."]
        pub mod gestures {
            #[path = "."]
            pub mod split {
                #[cfg(test)]
                #[path = "../../../🧵️gestures/🔪️split/🧪️tests/🔬️unit/🦀️.rs"]
                pub mod tests;
            }
        }
        
        #[path = "."]
        pub mod panels {
            #[path = "."]
            pub mod properties {
                #[path = "."]
                pub mod data {
                    #[cfg(test)]
                    #[path = "../../../📌️panels/🔍️properties/🏷️data/🧪️tests/🔬️unit/🦀️.rs"]
                    pub mod tests;
                }
            }
        }
        #[path = "."]
        pub mod commands {
            pub use semio_s_artifact_bim_model_shell::editor::bim::commands::{canvas_double_click, canvas_pointer_down, canvas_pointer_move, canvas_pointer_up};
            #[path = "."]
            pub mod canvas_pointer_move_laws {
                #[cfg(test)]
                #[path = "../../../🎮️commands/↔️canvas-pointer-move/🧪️tests/🔬️unit/🦀️.rs"]
                pub mod tests;
            }
            #[path = "."]
            pub mod canvas_pointer_up_laws {
                #[cfg(test)]
                #[path = "../../../🎮️commands/⬆️canvas-pointer-up/🧪️tests/🔬️unit/🦀️.rs"]
                pub mod tests;
            }
            #[path = "."]
            pub mod canvas_double_click_laws {
                #[cfg(test)]
                #[path = "../../../🎮️commands/👆️canvas-double-click/🧪️tests/🔬️unit/🦀️.rs"]
                pub mod tests;
            }
            #[path = "."]
            pub mod export_schedule_csv {
                #[path = "../../../🎮️commands/📊️export-schedule-csv/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod analyse_model {
                #[path = "../../../🎮️commands/🔎️analyse-model/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod import_model {
                #[path = "../../../🎮️commands/📥️import-model/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod export_model {
                #[path = "../../../🎮️commands/📤️export-model/🦀️.rs"]
                mod component;
                pub use component::*;
            }
            #[path = "."]
            pub mod export_sheets {
                #[path = "../../../🎮️commands/📄️export-sheets/🦀️.rs"]
                mod component;
                pub use component::*;
            }
        }
    }
}
