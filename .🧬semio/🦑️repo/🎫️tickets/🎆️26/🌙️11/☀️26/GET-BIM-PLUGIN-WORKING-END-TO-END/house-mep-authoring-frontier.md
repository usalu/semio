# House MEP Authoring Frontier

Independent IfcOpenShell validation in verify-mep-authoring.py checks the authored snapshot and both retained IFC captures. The sole MEP element is mep-tray-living, IfcCableCarrierSegment #2315. Its exact serialized source is in mep-authoring-json.vectors.json; the authoring property, set and relation are #5427–5429.

A private typed writer and fixture follow the final Component receipt, authenticate the complete authored Component extent and use the exact Tray containment receipt. Source-extension verifier 20261213T155923863Z-318-4fn9is passed on canonical 1557. Rust type checking, runtime execution and the normal production path remain unverified.
