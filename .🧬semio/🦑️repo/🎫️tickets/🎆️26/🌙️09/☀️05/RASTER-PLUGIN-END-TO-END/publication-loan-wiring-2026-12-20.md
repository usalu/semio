# Publication Retirement Loan Wiring

Native run `20261220T103131887Z-59570-8xlmwx` failed because composition publication referenced `NativeRetirementDecodeControl` from the base native-decoding crate. The type is owned by `semio-framework-value-native-decoding-loan`; the store publication method accepts that same type. The loan package has no custom lib name, so its Rust crate name is `semio_framework_value_native_decoding_loan`. Replaced the publication’s sole base-crate use and direct dependency with that owner.

The path-only lock sweep updated 8 matching authored lock rows, confirming registry rows unchanged (run `20261220T105835970Z-83364-issnvq`); 168 other rows already matched. Hub and Writer bridge were excluded for the parent’s concurrent lock resolution. Two unrelated Trinity nested lockfiles lack the entire loan package and need normal closure refresh before use. Native compilation remains pending; no build was started here.
