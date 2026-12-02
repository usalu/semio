# CAD Export Validation

The browser I/O journey now inspects the full downloaded STEP, OBJ and STL instead of accepting any nonempty file. The independent Three.js OBJ and STL loaders supply triangle positions; the checks reject invalid indices, nonfinite positions, empty or fully degenerate geometry, and compare the OBJ and STL triangle counts and spatial bounds for the same selected scene. Binary STL length is checked exactly; ASCII STL must have its envelope.

The STEP checker validates the ISO 10303-21 envelope, schema declaration and complete entity statements, unique IDs, all cross-references, finite Cartesian points, and the links from manifold solids to closed shells and those shells to advanced faces. It is a structural and topology witness, not a complete Part 21 grammar or independent STEP geometry reconstruction.

The language-neutral JSON fixture and eight direct positive/negative checks passed using the actual loader implementations. Against prior English and German browser downloads, OBJ and STL each yielded 150 nondegenerate triangles with matching bounds; STEP contained 1,569 entities, 280 points, two closed shells and two solids, with 1,902 resolved references. These older downloads exercise the checker and do not establish the outcome of the new component’s pending browser run.
