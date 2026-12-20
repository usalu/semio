# Process3D Lock Regression

The Process3D IO source still called the glTF formats owner, but its manifest had reverted to the full glTF dependency. Restored its direct narrow path. Workspace membership for machine recipes and measure records remained present.

The Process3D lock alone was reconciled: records and document-records gained their current direct edges; measure-records, machine-recipes, and glTF formats package records were added; IO now references formats. A strict TOML graph comparison preserved all unrelated records and removed 42 formerly reachable, now unreachable glTF packages. The stale lock had one additional glTF inference projection-tests record compared with the earlier 41-unit Cargo graph. Hub and all four extension locks retained matching record sections.

Graph reconciliation run `20261220T150301610Z-81422-9sp1tr` passed, followed by locked offline no-deps metadata run `20261220T150305758Z-81484-8t0uqk`. No compilation or full dependency resolution was run.
