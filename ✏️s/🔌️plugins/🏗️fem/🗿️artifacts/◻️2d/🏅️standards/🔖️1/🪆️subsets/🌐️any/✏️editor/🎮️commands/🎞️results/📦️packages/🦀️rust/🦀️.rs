//! 🎞️ `s.fem.fem2d` result commands: result display and result animation playback.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod fem2d {
        #[path = "."]
        pub mod commands {
            #[path = "../../../⏯️set-result-animation/🦀️.rs"]
            pub mod set_result_animation;
            #[path = "../../../⏱️result-animation-tick/🦀️.rs"]
            pub mod result_animation_tick;
            #[path = "../../../👁️set-result-display/🦀️.rs"]
            pub mod set_result_display;
        }
    }
}
