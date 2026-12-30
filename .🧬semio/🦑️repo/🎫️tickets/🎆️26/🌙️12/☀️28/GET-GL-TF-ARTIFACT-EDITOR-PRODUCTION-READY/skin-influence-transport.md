# Skin influence transport

The primitive body carries joints and weights as equally sized vertex-major arrays. Each vertex contains all consecutive VEC4 sets in ascending set order. A missing, duplicate, malformed, or unreadable set rejects the body instead of losing influences. Component sizing and allocation are checked.

The glTF 2.0 specification requires non-negative weights; float sums near one are a SHOULD, whereas normalized integer sums have exact requirements. Authored finite non-negative float values remain intact, including zero and non-unit sums. See [skinned mesh attributes](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#skinned-mesh-attributes).

The language-neutral fixture covers two vertices and three sets. Native tests compare its complete expected arrays after wire decoding and cover a single set, a gap, an unpaired set, nonfinite and negative weights, and a non-unit float sum. An independent glTF Transform NodeIO reader decoded all three sets and matched both expected arrays. The native build remains pending host capacity.


## Lower peak memory and normalized weights

The primitive body now collects skin pairs once and decodes a single accessor at a time into the final vertex order. It retains joint indices internally as 16-bit integers and writes the same 32-bit wire words. It checks component counts and reserves the encoded output with checked arithmetic before writing. It accepts unsigned byte or unsigned short indices without normalization, and float or normalized unsigned byte or short weights.

The original three-set fixture and its normalized-byte variant agreed with glTF Transform. A standalone Rust build of the production packing functions, with a fixture reader in place of the crate's accessor layer, emitted the exact bytes expected by Python for both cases and rejected unnormalized byte weights and duplicate semantics. Both native source files passed syntax parsing. The full glTF crate and its native regression are still queued.
