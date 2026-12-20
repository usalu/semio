# Cargo manifest recovery

The live Cargo workspace could not load because two path-dependency manifests were absent. Restored only those exact files from `.cache/f/lost`, verifying the recorded byte length and SHA-256, checking their lib source exists, and creating each destination exclusively so an appearing peer file would not be overwritten:

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧒️child/📦️packages/🦀️rust/Cargo.toml` — g1-m04 HLC `1797743750399-000003`, SHA-256 `be372cc3ab397e0ac9d9a681d9a54a561416accd7b54a9fefb8e3f6bd6a27a95`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/📖️help/🏭️catalogue/📦️packages/🦀️rust/Cargo.toml` — g1-m04 HLC `1797743750399-000002`, SHA-256 `d1631033c2ef2407409552adc5d0a5e76c96df2fd0001d0663d101c9b99ac7c8`.

Both were quarantined at the same HLC millisecond, consistent with the same replica event; the cause of quarantine is not established. Cargo `metadata --locked --offline --no-deps` for the child manifest now exits successfully. This confirms workspace manifest loading, not offline dependency resolution or compilation.

## Selection module recovery

The selection manifest and named lib were subsequently recovered with exact SHA-256 verification and exclusive creation: `Cargo.toml` `8096d0e88dfb0220392a582a31d2597cbbd40e2118a7fa35d5a6fbd972e4f25a` (HLC `1797744310955-000002-g1-m04`), and `🦀️.rs` `3698ed84187d7424e39bf05964fb70982eeedaa99783f2a8c5b8ca6f09562edf` (HLC `1797743419027-000037-g1-m04`). Cargo metadata `--locked --offline --no-deps` succeeded, but the lib named six absent siblings. At the coordinator's instruction these were recovered the same way, all HLC `1797743419027` from g1-m04:

| File | HLC suffix | SHA-256 |
|---|---|---|
| `policy.rs` | 000039 | e8050795d10c2031a7bb640283575d418690dda38dd50567063396ac8c493665 |
| `learning.rs` | 000036 | d4a46999bf80daa370bc22f6d96248a6f9db350aea9fc74ae9f79f098a407f8e |
| `current.rs` | 000035 | 856fd2ecc132e5a51b576bb4bbc5e88c002c630909c84f62ae270265556d8b8e |
| `notice.rs` | 000038 | e8002f11541436bad391118a82d1b34953ed89fc946b3675deacac8ad73a0610 |
| `growth.rs` | 000034 | f06e686517dfb803f56eb5aa7ed0053311d1ed13f7cc7e088841e2d9e3d07747 |
| `graph_plan.rs` | 000040 | cb3406e2eef5c471e395b716a5b7d9ca4fd8e89de8a2342b456e4fe1a9ff6646 |

All six pass read-only rustfmt parsing. Production typechecking and tests remain unrun.
