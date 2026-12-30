# Go staged append recovery

Both Go event stores now accept a superseded append marker only after matching the committed prefix and the exact staged batch and successfully replaying the complete journal. A longer journal with a mismatched batch or invalid suffix is rejected before the journal or marker is changed. The previous rollback for partial appends remains unchanged.

The events Go suite reads the shared `superseded-stage.json` cases; the CLI suite mirrors the same four cases because it belongs to a separate module. Both construct journals under test temporary directories and assert byte-for-byte preservation and marker state. The repository test-file request was started; its result must be checked before claiming a pass.
