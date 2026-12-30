# Large PDF image preservation and sample custody

The 1.2 MB, 3 MB and 8 MB browser journeys now verify saved image data and original text with both MuPDF and pypdf. MuPDF still checks every drawn image's decoded pixels and bounding box and the original words. The second reader walks actual PDF `Do` invocations, including nested Form XObjects, and compares a multiset of decoded sample hashes, dimensions and depth. It checks page count and independently extracts the original text and both edit markers. The second reader measures image samples and draw counts. The MuPDF geometry check remains necessary for placement changes. The pypdf path is specific to the XObject-based generated corpus.

The portable JSON cases passed both reader expectations on five generated outputs. The positive preserves edits and draws the same nested image twice. The other cases change a sample, remove one image draw, change only image placement, or leave out the second edit. The original 1.2 MB fixture and the previously generated edited PDF also passed both readers. The negative control with altered locations passes the sample multiset and fails the geometry check as designed. No newer browser output was available for this validation.

## Exact existing stress corpus

The two readers independently agreed on all decoded sample SHA-256 values for the same three fixture artifacts. Each draw uses a distinct 256 × 256, eight-bit Flate RGB sample body with 196,608 decoded bytes. All three use a 2,576-byte ICCBased sRGB profile with `/N 3` and `/Alternate /DeviceRGB`. The profile SHA-256 is `eddaf344b5edea13269e0d20055f335610e5e0b6e33e6e536f2701bc18c5f7d5`.

| Fixture | File bytes | Image draws | One logical sample role | Both published roles |
| --- | ---: | ---: | ---: | ---: |
| 1.2 MB | 1,185,544 | 6 | 1,179,648 B | 2,359,296 B |
| 3 MB | 2,958,726 | 15 | 2,949,120 B | 5,898,240 B |
| 8 MB | 8,081,277 | 41 | 8,060,928 B | 16,121,856 B |

The 8 MB input SHA-256 is `0f2652e24b101b48fcf59998190749f11d949706dc20ef853eb8718528db459f`. Its size matches the first-edit browser report in [R5-FIRST-EDIT-MEMORY-OWNERS.md](R5-FIRST-EDIT-MEMORY-OWNERS.md).

## Current source branch and limit of attribution

The controlled fast lifter in `🔨️modules/🖼️images/🎞️controlled/🦀️.rs:32–69` qualifies a direct DeviceGray or DeviceRGB name. Its encoded sampled-image alternative in `🚪️io/📦️foreign-artifacts/🦀️.rs:249–262` also requires the geometry to exceed 262,144 bytes. These ICCBased inputs are under that cutoff and lack the direct name. If the imported dictionary preserves that color-space declaration, this fast path declines them and the native reference lifter handles ICC through `lift_colour_space`. The cold image lifter reaches its Samples branch for Flate without a qualifying sampled-artifact reference. Its call site creates `to_vec_owner()`, returns an isolated packed Vec and clones the typed image for the second role. See `🔨️modules/⬇️lift/🪟️resources-and-fonts/🦀️.rs:246–276` and `🔨️modules/🖼️images/🦀️.rs:29–65`.

The dual-reader evidence establishes encoded fixture structure and exact logical byte totals. A runtime witness must still prove the dictionary route in the running build, live backing counts and whether any image work coincides with the 332,201,984-byte first-edit Wasm warning. Transferring the temporary owned Vec in the cold lifter would remove one intermediate copy per image in that branch. It would leave the independent graph and two image-role backings. See [IMAGE-LIFT-OWNED-HANDOFF-DRAFT.md](IMAGE-LIFT-OWNED-HANDOFF-DRAFT.md).

Run the two-reader vectors with `reload-large-oracle-selftest.py <ticket>/🗑️generated/<output>`. The CLI `reload-large-oracle.py <original.pdf> <saved.pdf> <edit marker> …` remains the one invoked by the sealed large browser journeys.
