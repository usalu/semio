# Asset-backed originals and image demand

Structured image layers can identify their preview by asset ID and also carry a stored original. Previously the preview-demand calculation ignored asset IDs and requested an original even when the preview had enough pixels, while the painting branch ignored the loaded original. The focused asset-backed test failed both expectations in receipt 20261230T155530196Z-30312-fc9wxu; receipt 20261230T155627177Z-44402-iogqk2 passed after resolving asset sources and painting the loaded original.

Original resolution demand also treated missing dimensions as zero although image painting defaults to 64, and signed dimensions or zoom could suppress demand. Receipt 20261230T155736429Z-61223-kq1aq0 reproduced the default-size mismatch. Demand now follows painted dimensions and scale magnitudes. Language-neutral fixtures specify the expected outcomes; sharp independently supplies preview metadata.

Startup, original-cap and layer-contract focused suites passed 16 tests in receipt 20261230T155814922Z-70475-zevmuv. This is a focused jsdom run with ticket-local Vitest setup, not an end-to-end browser release test.
