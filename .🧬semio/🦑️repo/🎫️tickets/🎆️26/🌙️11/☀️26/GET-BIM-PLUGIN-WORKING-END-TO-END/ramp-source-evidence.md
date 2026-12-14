# Ramp Source Evidence

The authored entry ramp has two straight centre segments with lengths 6 and 5 metres. Its three disjoint landings occupy [0, 1.5], [5.25, 6.75], and [9.5, 11] metres; the two flight intervals are [1.5, 5.25] and [6.75, 9.5]. The scoped source proof derives these values from the actual ramp and storey, rather than retaining fixture coordinates.

`ramp-run-verify.mjs` checked all five interval endpoint stations and heights against the two retained IFC captures. The middle landing crosses the turn and has two station intervals: its captured #2145/#2146 mesh contains 12 points and 20 faces. The start and end landing meshes contain 8 points and 12 faces each. The private Rust proof has only been syntax parsed, not built or run.
