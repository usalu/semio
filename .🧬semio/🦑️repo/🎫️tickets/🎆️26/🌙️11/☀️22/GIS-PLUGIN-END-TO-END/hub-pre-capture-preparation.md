# Hub Pre-Capture Preparation

The live-owned snapshot route now completes the existing bounded Cargo owner preparation for the exact Hub binary selection before taking the checkout snapshot. It uses the original invocation, control, compiler storage and owner preparation entry, and releases that preparation scope before capture. The ordinary live build and an already supplied sealed source bypass this step. This moves the lock refresh before capture; concurrent external changes still trigger the existing source proof and retry behavior.

The neutral fixture at 🌎️hub/🚀️local-bootstrap/🎛️host/🧪️tests/📸️preparation.json records the owner and selected arguments. The light Hub Host suite passed 29 tests / 220 assertions, including independent Ajv validation and TypeScript AST inspection of the supplied-snapshot branch and preparation-before-capture order. The new assertion failed before implementation. No compiler build was started.
