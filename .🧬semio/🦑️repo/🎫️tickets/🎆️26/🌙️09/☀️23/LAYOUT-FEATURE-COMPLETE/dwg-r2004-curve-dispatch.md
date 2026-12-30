# DWG R2004 curve dispatch

Layout’s native release run `20261227T024930785Z-93449-ixj27x` first failed when the DWG object writer imported separate ARC and CIRCLE encoders. Both imports were still present in retained source `c44e416b9086`. The same cut already contains the shared `encode_r2004_circle_or_arc_frame` implementation, which selects the corresponding object type and validates and writes its payload.

The live [object dispatcher](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export/📦️objects/🦀️.rs) now sends both variants to that shared encoder. The [extended curve test](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📤️export/🧪️tests/➕️extended/🦀️.rs) exercises the dispatcher with the existing JSON fixture. Its checks cover exact frame bytes, decoding with the existing reader, and rejection of invalid input.

The retained-to-live check `20261227T060324697Z-66540-d88lvu` confirmed the obsolete imports are absent from live source and the shared encoder file is byte-identical across the two sources. The pinned Rust compiler parsed both edited files in `20261227T060334576Z-66796-oyom5q`. Execution of the Rust curve test remains pending a compile. The next native release needs a newly captured source cut that includes the dispatcher repair.
