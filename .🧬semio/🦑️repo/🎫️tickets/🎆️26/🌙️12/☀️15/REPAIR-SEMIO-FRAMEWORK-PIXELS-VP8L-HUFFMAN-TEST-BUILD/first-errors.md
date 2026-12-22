# 🩹 First Errors of `semio-framework-pixels-vp8l-huffman` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-m21 at 2026-12-21T16:27:27Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-pixels-vp8l-job -p semio-framework-pixels-vp8l-entropy -p semio-framework-pixels-vp8l-huffman -p semio-framework-pixels-vp8l -p semio-framework-pixels-raster -p semio-framework-io-sqlite-snapshot-testing-backing -p semio-framework-test-transient-preparation-law -p semio-framework-test-typed-input-law -p semio-framework-test-original-snapshot-owners -p semio-framework-pets -p semio-framework-pets-kinematics -p semio-framework-pets-staging -p semio-framework-pets-character -p semio-framework-pets-contract -p semio-framework-pets-staging-draft -p semio-framework-pets-interaction -p semio-framework-pets-clearance -p semio-framework-pets-traversal -p semio-os-config -p semio-os-config-tests-1 -p semio-os-config-tests-2 -p semio-os-config-merge-policy -p semio-os-kernel -p semio-os-infinite-world-bridge`

## Error 1 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️dispatch/🧪️tests.rs:54)

```text
error[E0433]: cannot find `entropy` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️dispatch/🧪️tests.rs:54:20
   |
54 |         use crate::entropy::{LiteralFeatures, Vp8lLiteralCursor, output::Vp8lOutputStore};
   |                    ^^^^^^^ unresolved import
   |
help: a similar path exists
   |
54 |         use crate::semio_framework_pixels_vp8l::entropy::{LiteralFeatures, Vp8lLiteralCursor, output::Vp8lOutputStore};
   |                    +++++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️dispatch/🧪️tests.rs:54)

```text
error[E0432]: unresolved import `crate::entropy`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️dispatch/🧪️tests.rs:54:20
   |
54 |         use crate::entropy::{LiteralFeatures, Vp8lLiteralCursor, output::Vp8lOutputStore};
   |                    ^^^^^^^ unresolved import
   |
help: a similar path exists
   |
54 |         use crate::semio_framework_pixels_vp8l::entropy::{LiteralFeatures, Vp8lLiteralCursor, output::Vp8lOutputStore};
   |                    +++++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:79)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:79:52
   |
79 |     pub(crate) fn retirement_demand(&self)->crate::job::retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vecto...
   |                                                    ^^^ unresolved import
   |
help: a similar path exists
   |
79 |     pub(crate) fn retirement_demand(&self)->crate::semio_framework_pixels_vp8l::job::retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vector(&self.source)}else{crate::job::retire_one::vector(&self.roster)}}
   |                                                    +++++++++++++++++++++++++++++
```

## Error 4 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:79)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:79:111
   |
79 | ...retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vector(&self.source)}else{crate::job::retire_one::vector(&...
   |                                                          ^^^ unresolved import
   |
help: a similar path exists
   |
79 |     pub(crate) fn retirement_demand(&self)->crate::job::retire_one::Quote{if self.source.capacity()!=0{crate::semio_framework_pixels_vp8l::job::retire_one::vector(&self.source)}else{crate::job::retire_one::vector(&self.roster)}}
   |                                                                                                               +++++++++++++++++++++++++++++
```

## Error 5 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:79)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:79:161
   |
79 | ...te::job::retire_one::vector(&self.source)}else{crate::job::retire_one::vector(&self.roster)}}
   |                                                          ^^^ unresolved import
   |
help: a similar path exists
   |
79 |     pub(crate) fn retirement_demand(&self)->crate::job::retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vector(&self.source)}else{crate::semio_framework_pixels_vp8l::job::retire_one::vector(&self.roster)}}
   |                                                                                                                                                                 +++++++++++++++++++++++++++++
```

## Error 6 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:80)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:80:168
   |
80 | ...ress>,ValueError>{if self.source.capacity()!=0{crate::job::retire_one::release_vec(&mut self.source,effect)}else{crate::job::reti...
   |                                                          ^^^ unresolved import
   |
help: a similar path exists
   |
80 |     pub(crate) fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.source.capacity()!=0{crate::semio_framework_pixels_vp8l::job::retire_one::release_vec(&mut self.source,effect)}else{crate::job::retire_one::release_vec(&mut self.roster,effect)}}
   |                                                                                                                                                                        +++++++++++++++++++++++++++++
```

## Error 7 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:80)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️description/🦀️.rs:80:234
   |
80 | ...one::release_vec(&mut self.source,effect)}else{crate::job::retire_one::release_vec(&mut self.roster,effect)}}
   |                                                          ^^^ unresolved import
   |
help: a similar path exists
   |
80 |     pub(crate) fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.source.capacity()!=0{crate::job::retire_one::release_vec(&mut self.source,effect)}else{crate::semio_framework_pixels_vp8l::job::retire_one::release_vec(&mut self.roster,effect)}}
   |                                                                                                                                                                                                                                          +++++++++++++++++++++++++++++
```

## Error 8 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️dispatch/🦀️.rs:31)

```text
error[E0433]: too many leading `super` keywords within `crate::dispatch`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/🧾️dispatch/🦀️.rs:31:97
   |
31 | ...chError::Truncated)}else{let bit=super::super::source_bit(self.source,self.position).expect("admitted prefix source");self.positi...
   |                                            ^^^^^ this `super` would go above the crate root
```
