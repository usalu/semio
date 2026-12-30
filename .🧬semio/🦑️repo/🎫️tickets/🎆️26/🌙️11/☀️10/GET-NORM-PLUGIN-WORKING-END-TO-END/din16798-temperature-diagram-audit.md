# DIN 16798 seasonal temperature diagram

The scene called nonexistent `seasonal_design_temperatures_for_zone`. The existing zone report calls `part_1::seasonal_design_temperatures` with `checks::parse_usage`, so the diagram now uses the same canonical operation and inputs. The 20-row language-neutral design-temperature TSV marks German residential as outside the supported table scope; a SQLite scope query matched all rows in `20261221T053749928Z-72347-9jk2qi`. The prior scene test expected an unsupported German dwelling numeric scatter; it now verifies no fabricated reference series and unverified fixed-HVAC seasonal checks, aligned with the report. It does not introduce a numeric rule.

The shared test file was freshly read after the concurrent ventilation test change. No Rust build was started; actual compilation and scene test are pending the Base successor.
