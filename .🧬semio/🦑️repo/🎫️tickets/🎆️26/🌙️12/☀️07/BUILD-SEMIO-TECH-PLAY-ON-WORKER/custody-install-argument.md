# Custody Installer Argument

Automatic installer run `20261208T141356560Z-21474-iblkdi` failed E0061 because the diagnostic report caller supplied eight arguments to `read_repository_charge` after the API gained a ninth `JournalCustody` argument.

The live caller in `🔒️custody/report.rs` already passes `crate::JournalCustody::Held`, matching the current `budget.rs` signature. That mode holds the journal against writers during the report's mutating publication. No source was changed in this audit; the automatic installer must retry against the updated source to validate the build.
