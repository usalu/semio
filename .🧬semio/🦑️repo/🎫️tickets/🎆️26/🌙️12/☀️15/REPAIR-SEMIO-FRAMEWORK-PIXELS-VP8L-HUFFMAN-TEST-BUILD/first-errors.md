# 🩹 First Errors of `semio-framework-pixels-vp8l-huffman` (tests)

Workspace `Cargo.toml`, revision `tree-20261215T0000`, checked on g1-server at 2026-12-15T01:50:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-status -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions -p semio-framework-agent-sessions-tests -p semio-framework-filesystem-file-claims -p semio-framework-filesystem-folder-watch -p semio-framework-watch-policy -p semio-framework-event-log -p semio-framework-store-gate -p semio-framework-toml-syntax -p semio-framework-ecma-syntax -p semio-framework-rust-syntax -p semio-framework-pixels-gif -p semio-framework-pixels-png -p semio-framework-pixels-jpeg -p semio-framework-pixels-image -p semio-framework-pixels-vp8l-job -p semio-framework-pixels-vp8l-entropy -p semio-framework-pixels-vp8l-huffman`

## Error 1 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:79)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:79:52
   |
79 |     pub(crate) fn retirement_demand(&self)->crate::job::retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vecto...
   |                                                    ^^^ unresolved import
   |
help: a similar path exists
   |
79 |     pub(crate) fn retirement_demand(&self)->crate::semio_framework_pixels_vp8l::job::retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vector(&self.source)}else{crate::job::retire_one::vector(&self.roster)}}
   |                                                    +++++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:79)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:79:111
   |
79 | ...retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vector(&self.source)}else{crate::job::retire_one::vector(&...
   |                                                          ^^^ unresolved import
   |
help: a similar path exists
   |
79 |     pub(crate) fn retirement_demand(&self)->crate::job::retire_one::Quote{if self.source.capacity()!=0{crate::semio_framework_pixels_vp8l::job::retire_one::vector(&self.source)}else{crate::job::retire_one::vector(&self.roster)}}
   |                                                                                                               +++++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:79)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:79:161
   |
79 | ...te::job::retire_one::vector(&self.source)}else{crate::job::retire_one::vector(&self.roster)}}
   |                                                          ^^^ unresolved import
   |
help: a similar path exists
   |
79 |     pub(crate) fn retirement_demand(&self)->crate::job::retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vector(&self.source)}else{crate::semio_framework_pixels_vp8l::job::retire_one::vector(&self.roster)}}
   |                                                                                                                                                                 +++++++++++++++++++++++++++++
```

## Error 4 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:80)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:80:168
   |
80 | ...ress>,ValueError>{if self.source.capacity()!=0{crate::job::retire_one::release_vec(&mut self.source,effect)}else{crate::job::reti...
   |                                                          ^^^ unresolved import
   |
help: a similar path exists
   |
80 |     pub(crate) fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.source.capacity()!=0{crate::semio_framework_pixels_vp8l::job::retire_one::release_vec(&mut self.source,effect)}else{crate::job::retire_one::release_vec(&mut self.roster,effect)}}
   |                                                                                                                                                                        +++++++++++++++++++++++++++++
```

## Error 5 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:80)

```text
error[E0433]: cannot find `job` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️description/🦀️.rs:80:234
   |
80 | ...one::release_vec(&mut self.source,effect)}else{crate::job::retire_one::release_vec(&mut self.roster,effect)}}
   |                                                          ^^^ unresolved import
   |
help: a similar path exists
   |
80 |     pub(crate) fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.source.capacity()!=0{crate::job::retire_one::release_vec(&mut self.source,effect)}else{crate::semio_framework_pixels_vp8l::job::retire_one::release_vec(&mut self.roster,effect)}}
   |                                                                                                                                                                                                                                          +++++++++++++++++++++++++++++
```

## Error 6 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️dispatch/🦀️.rs:31)

```text
error[E0433]: too many leading `super` keywords within `crate::dispatch`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️dispatch/🦀️.rs:31:97
   |
31 | ...chError::Truncated)}else{let bit=super::super::source_bit(self.source,self.position).expect("admitted prefix source");self.positi...
   |                                            ^^^^^ this `super` would go above the crate root
```

## Error 7 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️simple/🦀️.rs:38)

```text
error[E0433]: too many leading `super` keywords within `crate::simple`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️simple/🦀️.rs:38:30
   |
38 |             let bit = super::super::source_bit(self.source, self.position).expect("admitted simple-code bit extent");
   |                              ^^^^^ this `super` would go above the crate root
```

## Error 8 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️normal/📋️roster/🦀️.rs:63)

```text
error[E0433]: too many leading `super` keywords within `crate::normal::roster`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/../../🧾️normal/📋️roster/🦀️.rs:63:45
   |
63 |                     let bit = super::super::super::source_bit(self.source, self.position).expect("admitted normal roster source");
   |                                             ^^^^^ this `super` would go above the crate root
```
