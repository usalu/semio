# Held Storage Backend Selection

Retained cut `5b131f38a02b` declares `SEMIO_NATIVE_STORAGE_BACKEND=directory-partition` as a supported selection on Darwin. Its backend selection test covers this override. The alternative requirement selector accepts `unprivileged,atomic-exchange`; the explicit backend names the intended provider. The Darwin default otherwise selects `mounted-image`.

`nativeStorageSelectionV1` prioritizes an in-process scoped selection over the environment. The playground child environment forwards its parent environment, but an async-local scope does not cross the process boundary. Setting the explicit backend in the original owned parent environment before spawning the held child lets both select the same backend without modifying the sealed cut or converting any store. A conflicting scoped override still takes precedence.

The held React child next checks the issued cut, original selection and demand channel, reads digest-qualified module/support artifacts, then opens a source-cut Vite channel with the default WFC engine facet and retains the activation checks through serve. Static inspection identified no further deterministic APFSX or capability mismatch; actual activation and listener remain runtime checks.
