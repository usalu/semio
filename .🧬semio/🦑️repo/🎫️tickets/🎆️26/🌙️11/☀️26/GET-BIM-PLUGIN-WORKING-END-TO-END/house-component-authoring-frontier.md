# House Component Authoring Frontier

Independent IfcOpenShell validation in verify-first-component-authoring.py checks the authored snapshot and both retained IFC captures. The first Component is cmp-basin, IfcSanitaryTerminal #2169. Its exact serialized source is in first-component-authoring-json.vectors.json; the authoring property, set and relation are #5391–5393.

A private typed writer and fixture follow the final Ramp receipt, authenticate the complete authored Ramp extent and use the exact Component containment receipt. Source-extension verifier 20261213T155511283Z-98470-o6jmzi passed on canonical 1554 with the editor source preserved. Rust type checking, runtime execution and the normal production path remain unverified.

All 12 sorted Component records and their exact IFC targets and JSON were independently verified in verify-components-authoring.py against both captures and snapshot; portable vectors are in components-authoring-json.vectors.json. A private fixture continuation covers the remaining #5394–5426 and source verifier 20261213T155643428Z-99151-ois2uz passed on canonical 1556. It has not been compiled or run.
