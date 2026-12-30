# Borrowed Pack cursor coupling spot check

Inspected the extracted `📽️source-turn.rs`, its cursor parent and `📥️body.rs`, and the published `FieldProjectionSource` trait in the DSL schema encoder. The selected projection methods used by these modules are present on the trait: `projection_identity`, `projection_view`, `projection_view_funded`, `projection_work_demand`, `projection_key_view`, `projection_key_view_funded` and `projection_key_work_demand`. The funded method return lifetimes and result types match the extracted source use; `performed_work` is `u128` and `remaining_work_units` is `u64`, matching the checked quote comparisons. The source-turn module's parent imports, `pub(super)` prepared types and methods, and crate dependencies were checked. No independently provable name-resolution, type, borrow or visibility failure was found in this limited inspection.

The observed source SHA-256 values were:

- `📽️source-turn.rs`: `cc6b00e5a83d86c5718b2e7715ae8742d885e5c294bb2f187b644c7e5bd70f35`
- `📥️body.rs`: `2f6cdd70688cb9dd2e9cec34c6de5f19ea9f36a280584fc2174f841daac6fde6`
- `🦀️.rs`: `911c04259a6a4f96b496e7febe0a619a77660fe5880d4968a6e93f435e729e6f`

No compiler or heavy tool was run. This is a spot check, not proof of compilation or correctness of the full Work accounting.
