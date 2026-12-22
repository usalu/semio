# Shooting prototype link profile

The authored Cargo profile policy now lists `semio-hub-shooting-component` among prototype components that select the existing lean link profile. The only setting changed for that selection is LTO: `thin` becomes `off`; optimization level, codegen units, debug information and incrementality match the prior prototype component settings. Other unlisted components retain thin LTO. A mixed component selection still uses thin when any selected component requires thin.

The neutral profile fixture covers Shooting alone and a mixed selection. Its focused Bun test failed before the policy change with `thin` instead of `off`, then passed all seven tests and 627 assertions after it. SQLite supplies the expected result and a separate TOML parser verifies the generated Cargo selector.

The selected Cargo profile remains named `prototype`, but its effective selector changes. Cargo unit admission keys include `profileDigest`, `compilerProfile`, and compiler arguments; fleet seed identities also include the profile digest. Therefore the named profile alone does not establish that the previously compiled thin-profile dependencies can be reused. No broad build or cache-reuse measurement was started, and the in-flight thin-profile invocation retains its already admitted configuration.
