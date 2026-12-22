# WGPU PNG owned mesh revision

The live batch exported SVG and then refused the PNG with `icon export mesh revision was invalid`. The shared icon GLB request authority issued a nonzero request generation but explicitly set revision to zero. The decoder preserved that revision in its mesh owner; the isolated PNG scene correctly refused zero. SVG only reads the mesh and did not impose the scene revision requirement.

Exact shared GLB requests now use their own unique issued generation as their revision. Other asset kinds continue using revision zero. The issuer refuses generation exhaustion rather than wrapping or issuing a sentinel revision. The decoder and isolated scene continue carrying and checking the original revision without substitution.

The existing Rust icon-delivery test now asserts each exact token has a nonzero unique revision equal to its generation. A small pinned-Rust harness compiled the exact live request function with a stub lower authority and passed the normal, independent-kind and exhaustion cases. The language-neutral fixture passed four Ajv and SQLite assertions. The full managed Rust test and rebuilt WGPU browser PNG remain to be verified.
