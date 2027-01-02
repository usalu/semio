# Draw vector canvas publication

Content-capable vector windows now borrow the current manifest's content directory when publishing the surface instead of cloning both maps and their keys. Fresh or explicit content requests still pass through the bounded carrier and current window owner. A steady publication with no fresh chunks reuses its request roster. The raster companion shares that request fast path. For a receiver without content support the vector path moves the complete inline picture into its carriers, avoiding another lane copy.

A chunk now records its starting group ordinal. The editor gets the group count from the final chunk and locates changed roots by binary search. Splitting a dirty chunk assigns ordinals inside its existing range. Later chunks keep their original ordinals. Invalid patch positions are rejected as a batch before changing the old picture, its fresh-resource list or its counters.

The shared fixture covers a late bad position, a group that splits a chunk, a later update to that split group, fresh content delivery, explicit current/obsolete requests, steady publication, and the plain inline fallback. The SQLite oracle passed for batch refusal, split ordering and resolved records. The syntax audit found no new diagnostics across 38 files. Focused source limits and whitespace checks passed, and the release source policy passed six checks. Rust compile and runtime acceptance are pending.

The frame still serializes its manifest lane and carrier tree on publication. Large content preparation and resource replacement still need a separately verified paid staging path.
