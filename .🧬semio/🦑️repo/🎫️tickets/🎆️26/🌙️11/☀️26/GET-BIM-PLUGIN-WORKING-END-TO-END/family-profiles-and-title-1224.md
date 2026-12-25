# 🧷️ Family profiles (C1, C2) and title block lines

In `ccx` (`family-profiles-c1c2-1224-ccx.patch`, then `title-block-lines-1224-ccx.patch`) and in live. Nothing compiled or run. A second agent read both patches: no defects found.

- Curtain-wall mullions with a family profile: `Quantity` now has the family as a parent.
- Wall sweeps with a family profile: resolved by `FamilyProfiles::resolve_sweep` for solid, take-off, wall-depth findings, IFC export and the tool preview.
- Title block: an empty project or drawn-by line prints the project's name or author; Properties shows it as a placeholder; new sheets start empty. No organisation cell exists, and there is no IFC sheet export.
- Fixture `🧬️families/🧷️trim` (`trim-fixture-1224.py`, area times length by hand; IfcOpenShell is not installed).

Open: a family-profile mullion still has zero depth for hosted openings, room obstacles and plan linework.
