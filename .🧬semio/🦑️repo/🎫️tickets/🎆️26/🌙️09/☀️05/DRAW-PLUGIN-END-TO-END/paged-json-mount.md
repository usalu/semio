# Paged JSON Owner Mount

The Draw guest imported `JsonBorrowedPagedOutput`, whose implementation and differential tests existed but were not mounted by the pack-json crate and borrowed sink test. Mounted the existing owner and test module; no runtime behavior was changed. The test uses the neutral JSON fixture, serde_json as an independent oracle, and checks funding and cancellation. Guest compilation and tests require a new source cut and remain pending.
