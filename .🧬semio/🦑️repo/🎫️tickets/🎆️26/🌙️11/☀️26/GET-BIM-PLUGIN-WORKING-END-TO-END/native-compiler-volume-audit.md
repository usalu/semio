# Native Compiler Image Audit

At the read-only sample, the Rust mount had 5,285,855,232 bytes free. The physical host had 29,389,430,784 bytes free, a 26,843,545,600-byte soft floor and a 14,495,514,624-byte hard floor. A historically observed 17 GiB cold lane exceeds the physical space above the hard floor. Neither a fresh lane nor a separate image changes this constraint.

The repository already declares Rust image shards: `u/l/<lane>` is a separately keyed image, with an 8 GiB working-set declaration and 100% headroom. The real shard ledger records earlier lane shard births of 9–16 GiB followed by retirement; it currently has no live lane image for `pb1951e`, so the directory alone does not establish a separate mount. Birth/relayout is mediated by the native image owner and host/budget rules, with exclusive partition custody; relayout can move data and is inappropriate for the held BIM lane.

The existing lane retention implementation checks claims, live descendants and explicit hold expiry before removal. A garbage-collection dry run named the warmed BIM lane, so running it would not preserve the requested acceptance artifacts. Do not weaken this admission or infer that a nominal image quota reserves physical host bytes.

No verified implementation defect or safe additional reservation was established. A sound way forward needs sufficient separately available physical capacity above the real host watermarks or a ready remote worker. No build, storage mutation or service action was performed in this audit.
