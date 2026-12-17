# Slot Boundary Owner Stage

The staged lower owner absorbs twelve existing cutter, cavity and planar machining modules without copying or modifying their source bodies. Machine-planning reexports the same public modules; the new owner depends on the existing cut-plans, B-Rep engine and document records owners. Neither cut-plans nor records depends on machine-planning. Dado and plunge native tests retain their existing module imports. Both Process3D and hub Cargo locks are staged.

The repository Rust source closure calculator measured the current candidate at 21 files and 143055 bytes for machine-planning and 14 files and 62924 bytes for the new owner. Against the full prospective Power Trowel and editor overlay it measured 24 files and 154050 bytes, and 14 files and 66769 bytes, respectively. Native and Wasm counts match. Syntax, TOML and path-length checks pass; no native compilation or production writes were performed.
