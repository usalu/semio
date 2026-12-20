# Archive Media Port Custody

The native build reported two E0308 errors because the retained archive completion now carries `(port, Media)`, while both producer methods accept `&Media`. The port is the declared input authority, so simply taking the second tuple field would omit the existing PluginApp boundary's validation.

The exact existing predicate is now a non-overridable declaration-level helper: the media must be intrinsic bytes, and the app's declaration for the retained port and schema must equal the media type. Both the existing PluginApp boundary and the mounted producer path call that helper before beginning or advancing. The mounted path borrows both fields from the retained pair and leaves the picker, source, target generation, cancellation and ownership flow intact.

The focused Bun/SQLite guard first exposed the old tuple binding and then passed one test and eleven assertions, including wrong-port, wrong-schema, wrong-value-kind and wrong-type cases. The guard checks source wiring and an independent truth table, not a compiled Rust execution. The managed Rust build and existing retained-source custody tests remain necessary; no duplicate compilation was started.
