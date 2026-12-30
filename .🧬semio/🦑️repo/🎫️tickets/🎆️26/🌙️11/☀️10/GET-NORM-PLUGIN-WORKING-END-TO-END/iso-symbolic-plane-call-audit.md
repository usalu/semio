# ISO symbolic-plane call

The Base failure was E0061: the symbolic-plane caller supplied the geometry catalogue to `static_symbolic_xy`, whose current API takes one `GeometryNode`. The helper checks static primitive and union geometry and returns no verdict for references. The existing language-neutral vectors require resolved reference geometry, transformed references, bound references and cycles, so removing the catalogue without resolution would regress their expected results.

The caller now resolves unbound catalogue shape references into owned geometry before calling the canonical one-argument helper. Missing or bound references, cycles and traversal beyond 128 levels or 10,000 nodes remain unverified. Existing object binding guard remains in place. The edited caller SHA-256 at completion was `c08a03671584c6be43184fd51cabb93520422e89877737b3aa3f244331e516d9`.

The 21 existing vectors include five reference cases. No Rust test or compile was run: even the managed light rustfmt check queued for a 512 MB reservation behind active builds, and was cancelled before admission to avoid displacing them. Successor verification must compile and execute the fixture test.
