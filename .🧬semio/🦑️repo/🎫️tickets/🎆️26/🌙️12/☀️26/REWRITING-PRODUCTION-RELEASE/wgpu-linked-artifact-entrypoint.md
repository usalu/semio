# WGPU linked artifact entrypoint

A direct import of the WGPU frame worker's linked artifact module was rejected because it requested `wgpuLinkedPrograms` (`20261228T162252967Z-76710-q7phm9`). The live linked-read provider exports the canonical `wgpuLinkedProgramsV1`, which returns records with the same plug-in, app and instance fields expected by the linked artifact source. The frame worker now imports and passes this existing callback directly. The provider, registry ownership, record data, and worker lifecycle are unchanged.

The first post-edit probe reached worker initialization and exposed the test harness's missing worker `location`. A second disposable probe supplied a worker URL, imported the actual module, and installed and retired the linked-artifact source successfully (`20261228T162334609Z-79120-9hy2c2`). This verifies linkage and registration, without claiming a mounted WebGPU rendering or cross-process artifact read test.
