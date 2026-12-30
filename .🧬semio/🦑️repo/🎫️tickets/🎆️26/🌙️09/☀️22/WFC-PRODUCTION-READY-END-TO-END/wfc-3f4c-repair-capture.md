# WFC 3f4c repair capture

Read-only bounded source comparison of held cut `3f4c103ca7e6b1a2c70e2fb78af7468960d560a7410f1e058f119f21f382afae` against live (`20261228T150104896Z-4627-x6av1o`, `20261228T150135543Z-7053-4axdbw`). The selected eleven files matched byte-for-byte, with no live timestamp change during each read.

The text-io (`513682c7320f632f`), space-member trait (`0151eb585861dd65`) and space-member implementation (`9482b166ac7091ea`) now all use `semio_os_spr::ByteReference`. Both owning manifests directly depend on `semio-os-spr`. The SPR facade `ca04c49d67e66fdb` reexports `protocol::ByteReference`; its manifest depends on replication and the replication manifest declares lib name `protocol`, establishing the same type path structurally. These manifests and facade match live.

Bitmap views root `9c096ee14569d5c4` retains both public nested mutation reexports and manifest `01dc4428422badb8` retains direct machine dependency. BRep spline preview `dade3055bd6fac45` retains `(s0, s1, mut segment)`. The preceding API check is recorded in [wfc-4963-repair-capture.md](wfc-4963-repair-capture.md); it was not rechecked in this spot check.

This is source evidence, not Rust compilation, full closure verification or proof against concurrent changes after observation. No build was started.
