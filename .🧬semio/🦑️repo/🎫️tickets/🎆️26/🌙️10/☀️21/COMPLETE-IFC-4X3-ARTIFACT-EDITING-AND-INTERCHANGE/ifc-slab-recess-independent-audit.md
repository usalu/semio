# Independent slab recess safety audit after R107

Static review of the recess overlay, report, case schema and cases, and R107 removal draft. No tests or geometry oracle were run.

1. **Freeze and fence the source revision.** The operation copies the caller command and position before awaiting, but passes the original snapshot to yielding admission and later reads snapshot.entities.length. A progress callback or concurrent owner can mutate source rows, values, header or length during admission. Capture an immutable snapshot before callbacks and atomically compare its revision when applying the diff. The report claims the entire input is captured; this applies to command fields, not the snapshot.

2. **Numerical remainder is not a minimum material thickness.** The EPSILON margins in metres and native units prevent zero or indistinguishable thickness but admit extremely thin material. If a meaningful minimum is required, define and enforce it explicitly. Structural adequacy is not established.

3. **Existing duplicate IFC GUIDs are not globally rejected.** Admission checks the two distinct proposed GUIDs against IFCROOT fields, but does not check existing roots against each other. Duplicate entity IDs are rejected. Decide whether global GUID uniqueness is required and enforce it if so.

4. **Structural ownership is not historical provenance.** A qualifying uploaded IFC can be edited based on structural exclusivity regardless of authorship, provided the caller may edit it and the exact immutable revision is fenced at apply. The checks cannot prove historical authorship. Existing through-cutter optional fields beyond the generated field set and inverse references to owned rows are rejected; host optional metadata is not categorically rejected.

The host must be a positive finite rectangular swept solid with identity profile and solid placements and +Z extrusion. Its valid local placement chain may rotate; inputs are host-local metres, so a world-space UI must transform separately. Unit conversion, finite coordinates, bounds and numerical margins are checked in both metre and native coordinates. Proposed cuts must be strictly inside and disjoint from full-depth admitted existing through-cuts; overlap, touch, partial cuts, existing recesses, shared chains, out-of-bounds cutters and cutter metadata are rejected. These checks cover a narrow subset, not arbitrary IFC geometry.

The neutral cases cover shallow, overlap, touching, outside and depth boundaries, but do not encode host shape, transforms, units, ownership, snapshot revision, duplicate GUIDs or a meaningful minimum thickness. Add tests for these conditions when integrating. Reported oracle results were not independently reproduced.
