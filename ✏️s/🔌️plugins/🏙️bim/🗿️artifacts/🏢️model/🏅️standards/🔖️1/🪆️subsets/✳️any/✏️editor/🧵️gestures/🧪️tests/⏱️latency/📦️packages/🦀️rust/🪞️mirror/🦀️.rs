//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod bim {
        #[path = "."]
        pub mod gestures {
            #[cfg(test)]
            #[path = "../../../🦀️.rs"]
            pub mod latency_tests;
        }
    }
}
