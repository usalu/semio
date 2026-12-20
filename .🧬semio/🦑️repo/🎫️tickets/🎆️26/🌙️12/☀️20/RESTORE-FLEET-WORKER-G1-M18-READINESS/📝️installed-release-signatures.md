# Installed Release Signatures

The five retained local native repo generations under `~/.local/share/semio/repo/g` each passed macOS `codesign --verify --strict --all-architectures`. For each one, the certificate fingerprint in its displayed designated requirement differed from the machine's currently published signing fingerprint. This is a read-only observation of installed generations, not verification of the full release receipt or of the green candidates rejected by attempt 417. None of these five can be assumed to satisfy the current machine-pin requirement merely because its signature is structurally valid.

The active replica reported 22,515 incoming entries and no health failures at the sampled status. Do not select or re-sign an old executable to bypass adoption; wait for a consistent source capture and use the normal locally signed build and verification path.
