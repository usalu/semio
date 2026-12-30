# Report download ownership

The Report window resolves its selected report against the persisted snapshot during render. A row target can capture that report ID, but the retained exchange reducer constructs a ConfigView without a window; it cannot safely look up the invoking window selection itself. A distinct host-only download command must accept that captured ID, resolve it again in the command snapshot and fail when absent. The command needs typed declaration, wire decoding, exchange extent and factory registration, publication contract, dispatch and window row target. Existing exportProgram remains whole-document export.

No report download implementation or verification was completed in this investigation. The output fixture, multiline preservation, action publication and download byte checks remain outstanding.
