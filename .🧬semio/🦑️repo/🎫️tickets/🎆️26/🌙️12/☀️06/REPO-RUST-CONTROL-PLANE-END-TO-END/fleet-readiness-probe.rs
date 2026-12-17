//! 🧪️ Links the native readiness laws to the compiled template renderer.
extern crate self as semio_framework_repo_js_regex;

mod readers {
    pub mod native {
        pub use semio_framework_repo_dashboard_fleet::store::format_template;
    }
}

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔡️js-regex/🦀️.rs"]
mod regex;
pub use regex::Regex;
#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🦀️.rs"]
mod readiness;
