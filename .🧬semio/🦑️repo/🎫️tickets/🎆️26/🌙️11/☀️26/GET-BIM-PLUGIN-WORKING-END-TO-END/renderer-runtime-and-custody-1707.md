# Fixture recovery and renderer test inventory

After restoration of the graph diagnostic fixture schema, custody module import and Ajv validation of all five maintenance owner fixture rows passed (repo run 20261220T170655260Z-31691-jg901s). No canonical image was touched.

The BIM acceptance runner test reached 24 passed and one failed (20261220T170630277Z-31566-3528fw). Its publication-scope case hit a separate missing BlindPutPolicy in the live tiers schema; the runtime agent owns this segment.

PluginRuntime suite 20261220T170702351Z-31750-vg7oez: 72 passed, nine failures including three import errors. The six typed-download tests passed. Additional failures were missing wake fixture values, missing surface-receipt support or imports, missing retained UI projection and intake exports, two signed-text cancellation timeouts, an activation-authority assertion, and turn-settle effect handoff.

The effect-handoff test passes an obsolete callback at argument 11, which is currently cancellation. The current implementation gathers effects until after accepting patches; the failed test asserts that job effects survive a subsequent patch rejection. That assertion cannot safely be removed or replaced with a synthetic witness: no current equivalent production handoff was found, and a real lost-custody issue remains possible. No renderer production changes were made in this investigation.
