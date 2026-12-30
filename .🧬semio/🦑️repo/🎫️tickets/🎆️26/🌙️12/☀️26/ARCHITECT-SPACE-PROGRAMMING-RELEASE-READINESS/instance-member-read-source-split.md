# Paid member-reader ownership and release source admission

The host descriptor prerequisite completed on the immutable 401a172fdb23 cut. Its Architect WASI admission failed at unit 567 of 968 because `semio-plugin-instance-app` contained 265,411 authored bytes against a 262,144-byte limit. The `read-bytes-exceeded` diagnostic named `📖️root-read.rs` because that file was the next read after the unit had almost exhausted its aggregate allowance. The source cut and reported cap were kept intact.

The paid member-read slot, construction owner and query state moved as a group to the existing `semio-plugin-instance-children` owner beside its root snapshot and paged query. The three owner definitions and their lifecycle implementations are byte-identical across the move. The Store-facing operations call the same root admission and paged-query functions under the same retained source. The mounted instance retains its existing public type reexports and method signatures. There is no new dependency or lock edge. The former 14,700-byte file is now a 2,842-byte façade. Rust syntax parsing with `rustfmt` succeeded in `20261229T161440686Z-30873-k4irs6`.

Static production source measurement is below the gate for both owners, at 253,553 bytes for instance-app and 165,576 for instance-children. The other split put decl-app at 260,392 and decl-original-read at 89,977. The detailed scan is `20261229T161946237Z-39122-yjj1vt`; a production advisory scan over 183 Plugin and Store manifests in the Architect lock found no overage (`20261229T162157351Z-43283-s6woex`). It covers default-feature host, WASI and browser sources. The selected compiler graph remains authoritative for release admission. The instance-app host-test harness still measures 268,238 bytes and needs a separate reduction.

The new exact release pipeline began with descriptor receipt `20261229T162006227Z-39696-kf5iwo` and watcher `20261229T162011769Z-39875-kcjlrp`. It was still waiting for its initial memory reservation when this note was written. The installed Pages proof remains runnable.


## Host test closure and broader source scan

The later live cut moves the portable archive member byte-reference codec to the existing mounted-members crate. The composer imports the same codec, and its original Rust fixture tests stay at the same path with an unchanged SHA-256. No manifest or dependency change is needed. The mounted instance host-test closure now passes the cap at 255,759 bytes and 3,325 active lines. The two near-limit warnings are expected. The production advisory scan also mapped all 810 local package names in the Architect lock to unique manifests and found no hard overage or unavailable closure (28 near warnings, `20261229T162408929Z-47397-f26aim`). That broad scan predated the archive codec move and does not replace compiler-selected guest admission.

The replacement coordinator remains queued for 768 MB. The doctor dry run found no stale leases or dead sessions eligible for repair. The retired 401a source hold was released without modifying its snapshot or any peer process (`20261229T145138018Z-11659-e64if8`). The replacement coordinator will capture its own source after admission.
