# 📦 Incremental DWG object records

DwgObjectRecordsCursor owns decompressed object bytes and handle rows, sorts rows by physical address and accepts the same borrowed class catalog on every step. Each step decodes at most the requested number of rows; dropping it cancels. Duplicate and zero handles, record damage notices, older owned-record linking, anonymous block-name restoration and dropped-reference pruning retain their previous behavior. The synchronous wrapper now drains this cursor.

A neutral TSV fixture checks bounded progress, physical ordering, duplicate suppression and damaged-record notices. An extended encoded drawing regression compares one-record stepping against the synchronous decode. An independent JavaScript ordering check returned handles 9 and 5 for the TSV rows. No native test was run in this pass.

Sorting on construction, final relationship/name/prune reconciliation, and decoding a single large record are still synchronous. The section and handle-map stages and snapshot assembly are separate work. The caller must pass the same class catalog on every step and drop the cursor after Ready.
