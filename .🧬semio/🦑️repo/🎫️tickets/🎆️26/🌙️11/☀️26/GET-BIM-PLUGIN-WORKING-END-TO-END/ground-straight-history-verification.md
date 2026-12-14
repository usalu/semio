# Ground Straight Historical Verification

Independent IfcOpenShell verifier verify-ground-straight-history.py passed vector SHA-256 2361a985cbc9f5e74dc8bc86d64661cd4b683aa9d98736ec02c39c42afe6ae67 against both pinned historical captures. It checks seven source ordinals, axes, storey/top/phase, authored opening keys, actual wall placement, body/depth, axis geometry and material; actual separate IFC void and optional fill relationship types and host links are checked. Each capture rejected in-memory foreign host, wrong storey placement and reversed axis mutations.

Managed light run 20261212T180637533Z-74476-e6fw5p exited 0 using the existing locked workspace Python. This is historical oracle verification, not staged runtime acceptance. No build was run.
