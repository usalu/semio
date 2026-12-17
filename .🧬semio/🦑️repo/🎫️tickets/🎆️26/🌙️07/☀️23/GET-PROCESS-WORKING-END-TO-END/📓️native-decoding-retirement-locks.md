# Native decoding retirement lock edges

The Hub, framework and S Cargo lockfiles now represent the new native-decoding retirement owner: native decoding depends on `semio-framework-value-native-decoding-retirement`, that package depends only on `semio-framework-value-control-physical`, and Job Context Step no longer depends on the retirement package. The missing retirement package row was added to the S lockfile; unrelated package data was preserved.

A capacity-governed independent Bun TOML parse checked the three updated files and the root lockfile. Each contained exactly one retirement package, the stated sole dependency, one decoder edge and no Job Context Step edge. No Cargo build was run.
