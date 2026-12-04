# XLSX Worksheet Source Live API

The Demonstrator build reported a private `XmlNode` import and a missing `ArrayCreationPreview::revision_target`. The current live vocabulary revision module publicly reexports `XmlNode`. The current canonical-edit preview defines the required public `revision_target(&XlsxSnapshot)` returning the part index, one-element path and `WorksheetChildInsertion`; the recalculation module reexports that exact preview type. The retained caller verifies the preview owner and Store read before using the projection, and the projection checks snapshot pointer identity.

A read-only source and TOML dependency check confirmed these current declarations and their matching call shape. Their source timestamps and the earlier compile order are consistent with the in-flight build seeing dependencies from different moments, but a fresh actual Cargo build remains necessary to confirm. No product file was changed and no heavy build was started.
