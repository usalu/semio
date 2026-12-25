//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.


#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod bim {
        #[path = "../../../../../📋️clipboard/🦀️.rs"]
        pub mod clipboard;

        #[path = "."]
        pub mod gestures {
            #[path = "../../../../../🧵️gestures/🏗️frame/🦀️.rs"]
            pub mod frame;
            #[path = "../../../../../🧵️gestures/🫧️overlay/🦀️.rs"]
            pub mod overlay;
            #[path = "../../../../../🧵️gestures/🎯️select/🦀️.rs"]
            pub mod select;
            #[path = "../../../../../🧵️gestures/🔪️split/🦀️.rs"]
            pub mod split;
            #[path = "../../../../../🧵️gestures/👯️duplicate/🦀️.rs"]
            pub mod duplicate;
            #[path = "../../../../../🧵️gestures/✂️reshape/🦀️.rs"]
            pub mod reshape;
            #[path = "../../../../../🧵️gestures/📐️corner/🦀️.rs"]
            pub mod corner;
            #[path = "../../../../../🧵️gestures/🪃️fillet/🦀️.rs"]
            pub mod fillet;
            #[path = "../../../../../🧵️gestures/🖌️match/🦀️.rs"]
            pub mod matching;
            #[path = "../../../../../🧵️gestures/🪑️place/🦀️.rs"]
            pub mod place;
            #[path = "."]
            pub mod viewports {
                #[cfg(test)]
                #[path = "../../../../../🧵️gestures/🖼️viewports/🧪️tests/🔬️unit/🦀️.rs"]
                pub mod tests;
            }
        }
        
        
        #[path = "."]
        pub mod commands {
            #[path = "."]
            pub mod move_storey {
                #[path = "../../../🦀️.rs"]
                mod component;
                pub use component::*;
            }
        }
    }
}
