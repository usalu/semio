# Flow App Closure Prelude

Flow's editor and viewer import the PluginApp closure prelude. The generated trait signature references `semio_framework_value`, and the live prelude now reexports that existing plugin dependency. The two app crates therefore do not need new direct dependencies. The source change appeared concurrently and was not edited in this investigation.

A focused fixture checked the actual signature and both imports, validated its language-neutral data with Ajv, and compiled three isolated crates with the pinned Rust compiler. The consumer compiled with only the plugin stub as a direct dependency. The test passed nine assertions. This does not replace a real Flow build; the failed captured cut predates the fix and a retry needs a fresh cut.
