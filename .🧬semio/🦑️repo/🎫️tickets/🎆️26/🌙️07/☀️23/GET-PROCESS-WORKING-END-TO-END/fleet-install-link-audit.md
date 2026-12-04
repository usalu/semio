# Fleet Install Link Classification

The g1-m05 dependency log reported a fleet seed skip for a non-relocatable `node_modules/@semio-tech/2d-compute` link. While investigating, the live shared implementation changed: its `fleetInstallLinkBindingV1` now classifies drive-absolute and namespaced Windows link targets against the signed source root, and the same classification feeds publisher metadata and restoration. The separate earlier first-non-relocatable walker is no longer present.

Focused tests on the current code passed the independent Windows path oracle (20 assertions), portable cross-drive fingerprint (3), and POSIX root-prefix/dot-escape refusal (2). The neutral corpus also includes foreign drives, boundary lookalikes, drive-relative and escaping paths. The implementation deliberately refuses UNC roots and component-case differences; it recognizes drive-letter case and namespaced drive paths. These local fixture results do not prove the actual Windows fleet seed was accepted. No shared implementation edits or remote actions were made for this audit.

A later TypeScript edit-health report identified closed-union comparisons against neutral JSON strings in fleet-collect tests. Only matcher comparison types were widened; the signed cache-host and pickup-owner runtime tests passed two tests and 16 assertions. A full edit-health rerun is still needed.
