# World3d browser export repair

The hover handler and its capability fixture required the missing hover context and declaration check. The shell now provides that capability for each primary and spawned application.

The last-picture component still used a removed global picture registry and the former camera handover signature. It now owns a registry per view and passes the document identity to the existing scoped camera handover.

Focused verification: `repo test-file` for the hover-capability and painted-window suites and `repo typecheck --no-importers` for the changed renderer files were cancelled after waiting in the shared snapshot queue; neither produced a result. The existing hover fixture covers declared and undeclared publication and local paint.
