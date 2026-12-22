# Component codec feature boundary

Remodel directly uses generic mesh import leaves for glTF, STL, OBJ, PLY and LAS, and generic mesh export leaves for glTF, STL, OBJ, PLY and LAS. Those remain available. No Remodel source references the generic mesh-to-PNG serializer; Remodel's snapshot and image output are separate paths.

Generic Stdio mesh export now makes PNG a default feature. It owns the PNG serializer and composer entry, and the drawing, drawing-PNG and PNG dependencies. Default Stdio keeps the same ordered entries. The all-format `encode_mesh` is present when both DWG and PNG are enabled, avoiding a dispatch that advertises unavailable formats. Remodel's existing shared workspace declaration disables those defaults. This is a dependency boundary, not evidence that the final component fits the memory ceiling.

TOML/source checks passed. The guest worker is checking the locked WASI feature tree and inverse paths; other dependencies may retain drawing. Actual compilation, default behavior, link memory and any lock synchronization remain to be verified.

The guest worker subsequently ran the positive locked WASI component tree successfully (run `20261221T022023899Z-17406-56le8j`); it contains no Stdio Semio drawing packages, and no Hub lock update was required. Final component link size and memory remain unverified.

## Hub aggregate dependencies

Removed nine unused direct Stdio aggregate dependencies (glTF, JPG, JSON, LAS, MP4, OBJ, PLY, PNG, STL) from the Hub Remodel package after inspecting its Rust root and path modules. The actual typed Remodel artifact and editor IO dependencies remain. Hub offline workspace lock refresh succeeded in run `20261221T024254183Z-57134-wrx18e`. Rust graph membership alone does not establish a final linked-size reduction.

The current mesh import and export feature manifests were checked after a transient invalid shared-tree state: all DWG and PNG dependencies named by their features are optional.

A possible further carve is the generic Semio image import/export package: each registers BMP, GIF, JPG, PNG and TIFF by default, while the Remodel IO source directly references the PNG leaf of each. A default-preserving per-format feature boundary would need to gate both modules and composer entries, then be verified against all other paths and the locked guest graph before claiming a benefit. No image feature edits have been made.

The current `remodeling/.../io/🦀️.rs` declares PNG as its still-image scene format and references only `SemioImageFromPng` and `SemioImageToPng`. These are leaf modules inside generic image import/export packages, not independent Cargo packages: selecting a narrower existing package is therefore unavailable. The editor media picker also accepts JPEG; its bounded image engine handles that separately and must remain functional. A clean finer split could promote the existing leaf modules into packages composed by the full aggregate, or use default-preserving per-format features on that aggregate. No image changes were applied during the ongoing diagnostic.

Locked guest inverse-tree analysis after the Hub cut found both generic Semio image IO packages reachable directly only through Remodel remodeling-io. BMP and GIF aggregates occur solely through those packages; TIFF also occurs through JPG, and JPG is separately required by Remodel images. The generic glTF aggregate and glTF formats aggregate are absent. This is graph evidence, not proof of final retained code size.

## Generic image codec feature boundary

The import and export crates now default-enable BMP, GIF, JPG, and TIFF while keeping PNG unconditional. Each optional format gates both its conversion module and registered composer row. Remodel selects no default features for these two packages; its separate JPEG media decoder remains untouched. Static manifest and composer symmetry checks passed in run `20261221T024849136Z-63168-eor9uk`. Offline Hub and Remodel lock refreshes succeeded in runs `20261221T024829626Z-62701-ok99fg` and `20261221T024829626Z-62702-b1nxmd`; the Remodel lock removed BMP, GIF and TIFF aggregate packages. Guest locked-tree and actual link verification remain separate.

The positive locked/offline WASI tree in run `20261221T024847835Z-63146-ps6yi5` confirms BMP, GIF, TIFF and DWG packages are absent; JPG and PNG remain, along with both generic image IO crates. This establishes graph selection, not final linker memory.
