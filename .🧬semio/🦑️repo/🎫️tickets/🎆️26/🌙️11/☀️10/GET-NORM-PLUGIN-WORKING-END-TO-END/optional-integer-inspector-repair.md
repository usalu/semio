# Optional Integer Inspector Repair

Managed native run 20261213T173831324Z-53511-m96tdm failed because the shared inspector used FieldKind::OptionalInt while its defining enum did not contain that variant. The variant is restored beside Int. It selects the existing blank-capable quantity control with zero decimal precision; the existing sampling UI preserves the difference between absent and explicitly zero values.

Added a direct field-view regression for null and zero, range and step. Existing sampling rendering coverage also checks clearing explicit zero in English and German. Pinned nightly rustfmt parsed the edited source and test. repo test-file --dry-run resolved the test to the shared inspection Cargo library; actual native test execution is left to the managed build to avoid duplicate native work.
