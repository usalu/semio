# Shared-String Reference CDATA

Shared-string mutation planning previously ignored CDATA index values and treated mixed XML text segments as separate integers. Removal could therefore consider a referenced string unused, and insertion or removal could leave indices unchanged or shift the wrong index. Inventory and reference shifting now concatenate text and CDATA in document order; shifted values are written through the first original text segment while clearing the others, preserving their XML node kinds and unrelated children.

The neutral cases cover a CDATA-only index and a mixed text/CDATA index. OpenPyXL reads the original and shifted indices; a shaped Rust harness compiles the actual inventory and shift functions, applies their diff, and verifies the resulting reference. It failed before the change and passes afterward. This does not claim a native full build or mounted execution.
