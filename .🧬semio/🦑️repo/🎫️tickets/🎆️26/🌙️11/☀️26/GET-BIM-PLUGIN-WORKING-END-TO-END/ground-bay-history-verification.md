# Ground Bay Historical Verification

Independent IfcOpenShell verifier verify-ground-bay-history.py and portable ground-bay-history.vectors.json passed both SHA-256-pinned historical House captures. It checks all #687–707 entity types, key ordered and typed geometry references, source opening keys, and three in-memory negative mutations per capture: a same-coordinate foreign IFC point, foreign storey placement and swapped contour segments. Run 20261212T175030466Z-62644-qnyxym exited 0 through managed light Bun using the existing locked workspace Python.

This validates the historical verifier and its negative checks; it does not prove staged Rust receiver behavior or complete opening export. No build was run.
