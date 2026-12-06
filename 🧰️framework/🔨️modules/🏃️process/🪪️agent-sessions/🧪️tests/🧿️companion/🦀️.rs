//! 🧿️ Companion tests of the agent-session registry, its process ancestry and the test sandbox reclaim.
//!
//! 🧭️ The tests are mounted unchanged from the production tree and reach the repo CLI through its explicit test seam only.
#![cfg(test)]

#[path = "../.."]
mod sessions {
    use semio_framework_repo_cli::repo_cli::test_seam::sessions::{
        atomic, attach, client_process, close, derive, list, now, number, open, read, registry_milliseconds, rows, shares, state, text, token_exists, Close,
    };
    use serde_json::{json, Value};
    use std::{fs, path::PathBuf, time::Duration};

    #[path = "🌿️current/🧪️tests/physical.rs"]
    mod current;
    
    #[path = "🧪️tests/🦀️.rs"]
    mod tests;

    #[path = "🧪️tests/🧭️ancestry"]
    mod ancestry {
        use semio_framework_repo_cli::repo_cli::test_seam::sessions::ancestry::{linux, ps, windows};
        use serde_json::{json, Value};

        #[path = "🦀️.rs"]
        mod tests;
    }

    #[path = "../🧪️testing/🏖️sandbox/🧪️tests"]
    mod sandbox {
        use semio_framework_repo_cli::repo_cli::test_seam::sessions::{number, rows, text};
        use semio_framework_repo_cli::repo_cli::test_seam::sessions::sandbox::{abandoned, count, reclaim, PROTOCOL};
        use serde_json::Value;
        use std::{fs, path::PathBuf};

        #[path = "🦀️.rs"]
        mod tests;
    }
}
