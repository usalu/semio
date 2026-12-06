# Hub Release Compiler Memory

The full signed Hub run terminated when its os_hub rustc process reached 9869 MB against the 9830 MB local-unit cap. The exact release command had opt-level 3, thin LTO and one codegen unit. Existing schema-owned native release codegen overrides already select eight units for other heavy Hub crates. The Hub workspace policy now applies the same bounded setting to semio-hub; global release optimization, thin LTO, the default codegen setting and Warden remain intact.

The actual repository workspace resolver maps 🌎️hub/📦️packages/🦀️rust/Cargo.toml to 🌎️hub/Cargo.toml, exactly matching the override. Neutral macOS, Windows and Linux fixture cases and isolated/prototype/Wasm/descriptor exclusions use both Bun TOML and the third-party @iarna/toml parser. Four focused Hub/MCP profile and actual-owner tests passed 128 assertions. The initial focused test failed before the schema change.

No compiler build ran in this slice. Eight codegen units are an evidence-based mitigation, not proof of a specific peak-memory reduction or speed; the managed Warden relaunch must measure whether os_hub now completes under its unchanged cap.
