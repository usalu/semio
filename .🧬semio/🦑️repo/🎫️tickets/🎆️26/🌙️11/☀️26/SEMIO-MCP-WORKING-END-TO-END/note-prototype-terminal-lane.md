# Note Prototype Terminal and Lane

After `prototype-00` starts, `🗑️generated/note-stock-loan-owner.err` reports exactly two E0425 errors in `semio-plugin-document-media`, both missing `semio_framework_job::OriginalNativeDecodeSource` in `🗄️document-archive-load/📥️paged-parent.rs` at lines 90 and 154. The final compiler summary confirms two errors and 36 warnings. The preceding E0432 is from an earlier separate native failure. The Note component was not linked.

The recorded compiler lane is `p7fcaa6`, and its `semio-snapshot-root.json` binds it to `/Users/ueli/.l/3f08/c/f76fc2b08eeb`. At the 16:47 UTC sample its `lane.json` records Note as the crate and `holdUntilMs` corresponding to 17:16:42.528 UTC. The component lane owner holds an unsuccessful lane for restart. Pool warm selection matches workspace, crate set and source origin; component origin is the hash of the physical source root. A newly captured different checkout therefore does not match that held cut's origin and is not guaranteed to use this lane. The original immutable cut cannot contain a subsequent fix. A new cut must go through its normal checkout, publication and lane acquisition custody.

Read-only inspection only; no build or production edit was performed.
