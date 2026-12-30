# R267 standalone IFC editor release

R267 is staged in the Pages checkout. The eight-file inventory totals 6,627,809 bytes with SHA-256 `480cd5656492fee346c281879474c8777e42953b1accc2a12528303360109a6f`. The user retains commit and push.

Applying an equivalent IFC4.3 scalar value consumes that property's draft and preserves the unrelated pending Name field. The edit path still commits different scalar values and the no-op export stays byte-exact. The previous R264 build reproduced the draft loss (`20261229T225758359Z-44788-2ujf48`). Exact R267 Chromium passed 4 tests and 37 assertions, including the original path, subsequent inputs, and history protection (`20261229T230344377Z-58738-2ey11p`). [Property and Name evidence](ifc-property-noop-name-release.md)

Strict candidate and ordinary validation passed (`20261229T230231126Z-55065-1gsm17`, `20261229T230425358Z-60544-zn06zo`). Two independent bundles authenticated (`20261229T230248613Z-55886-eupk4d`). The guarded source plan `58f1ef24de3c7d93b8642f26d8adc2ebf89cc09fa9b151f8151b212a83ac3419` applied successfully (`20261229T230419136Z-60280-36npsj`), and the ordinary build matched all authenticated bytes (`20261229T230433426Z-60920-bxyyrx`). Checkout staging passed (`20261229T230445608Z-61483-1ksqr9`).

Independent checkout comparison matched every authenticated R267 byte (`20261229T230508381Z-62509-b4w69c`).
