# Dev renderer test authority

The React long test config now resolves virtual:semio-active-renderer using the production activeRendererPathV1 selector with WGPU explicitly selected for the Dev receiving fixture. The test no longer assumes VITE_SEMIO_RENDERER selects a module at runtime. It supplies and cleans up the static Store capability marker required by the actual WGPU adapter. Production renderer selection and boot were not changed.

Run 20261228T035429913Z-38769-mcij31 resolved the adapter and exposed the missing Store marker. After the marker and selector were supplied, official React config run 20261228T035616315Z-42172-b4s71o passed the isolated test (1 passed, 33 skipped). jsdom emitted nonfatal unimplemented media pause/load messages during disposal.
