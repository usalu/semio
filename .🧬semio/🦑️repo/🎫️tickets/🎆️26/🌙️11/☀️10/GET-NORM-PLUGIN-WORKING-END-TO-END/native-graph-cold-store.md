# Native graph cold-store birth

Native graph preparation wrote optional directory and file stamps, and lock closures, under `.cache/b/g/native` before opening the graph custody store. When the image was absent, custody refused publication but those writes left an unexpected sibling that prevented managed storage from creating the image.

The managed CLI route now opens custody before preparation, disables the optional unmanaged stamps, and writes lock closures to the existing `build-lock-closures` namespace inside the admitted mount. It refuses to publish without a producer identity instead of falling back to an unadmitted directory. No sibling cleanup is performed.

The focused Rust regression and its JSON fixture cover managed preparation without the native sibling. The Cargo test requested 4.6 GB and was cancelled while waiting behind the release graph admission; it has not been run. Rustfmt parsed the edited source, but its check reported existing formatting differences and does not establish compilation. The managed route loses incremental directory and file-stamp reuse until those caches have a declared managed writer namespace.
The native producer regression selector is `semio-framework-repo-graph-producer::tests::managed_preparation_never_creates_a_sibling_of_the_graph_image`. The real managed service reconstructed the graph image through its normal path before this native route was compiled.
