# Exact adjacency edits and inspection

A connect operation now looks for its authored adjacency ID before falling back to the first record for the undirected pair. Editing a duplicate pair updates the selected record, and undo uses the same lookup. An existing ID supplied with a different pair is refused. The Inspector offers direct choices for a selected adjacency's kind through that exact row's existing field action; the matrix still supports cycling.

The isolated production lookup passed all five neutral cases under receipt `20261226T222052743Z-19574-p20wgl`. SQLite independently checked selection and the Inspector's exact kind targets under `20261226T222207029Z-25838-82m64e` with 15 assertions across two fixtures. The full diff and undo and mounted Inspector tests remain pending.

## Delete and undo with duplicate pairs

A connect operation carrying an original index restores the exact record at that position, including endpoint orientation and its normalization flag. Pair fallback is reserved for ordinary connects without a restore index. The neutral exact-restore fixture passed six cases in isolated production Rust under `20261226T222655971Z-51011-iuwmrf` and independently against SQLite under `20261226T222525014Z-41627-483nt2`. The native mutation round trip still needs to run.
