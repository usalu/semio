# 🧨️ Unpacking without a bound (25 December, live-tree session)

A few megabytes of DEFLATE can expand about a thousandfold. Three inflaters in the view had no bound; all other callers already pass one. Corrected in live-next and in the view, not compiled there yet.

| Inflater | Reads | Now |
|---|---|---|
| `inflate_raw`, `zlib_decompress` in stdio deflate (`🧮️zlib/🔓️inflate-and-zlib-frame`) | the `.zlib` import and `decode_zip` | stops before 256 MiB; `inflate_raw_bounded(data, maximum)` for a smaller bound |
| `decode_zip` in stdio zip | see the list below | `decode_zip_bounded(data, maximum)`: refused by the declared sizes in all before a member is inflated (`ZipError::TooLarge`), and no member inflates past its own declared size. `decode_zip` uses 256 MiB |
| `zlib_decompress` in `semio-framework-pixels` | interlaced PNG | the exact size the header asks for; too little data is refused before the picture is allocated |

**Callers of `decode_zip` that read foreign files,** all bounded through it: `📦️opc` (docx, xlsx, pptx), bcf, idml, the zip editors and imports of stdio, block 2d/3d/5d, fem, forms (tables, import-form), layout, lowpoly, sourcing, vcs, space, architect, demonstrator. lowpoly has its own smaller bound of 64 MiB and answers `MediaTooLarge`.

**Already bounded before:** gzip of `🎒️pack`, `🗜️deflate/🎒️zip` and `inflate` of the framework, png encoding core and tiles of pixels, colour profiles, replication codec, the ifc catalogue, xlsx's controlled reader, OpenEXR depth in remodel, the TypeScript readers (`maxOutputLength`). Test oracles and build scripts were left out.

**Laws:** fixtures written by Python's zlib and zipfile: `🗜️deflate/…/🧪️tests/🧫️fixtures/🧨️inflation-bound/`, `🎒️zip/…/🧪️tests/🧫️fixtures/🧨️inflation-bound/`. One archive holds no valid DEFLATE data, so only a refusal before inflating passes. Both inflaters were run against the deflate fixture with plain rustc: every stream reads in full and is refused one byte below. The zip law has not run yet.

**Open:** the text of lowpoly's `MediaTooLarge` speaks of 100,000 faces, also for an archive.

## Other import limits that had been lost (25 December, 04:30)

g1-m11's lowpoly batch of 23 December 21:47 was overwritten within a minute by g1-m17 on the older text, and later by g1-m21 without a base. Put back on the author's present text, in live-next and in the view, not compiled:

| File | Limit |
|---|---|
| lowpoly glTF import | 2,000,000 elements for the whole file however often a mesh is reused, 1,024 parts, 256 materials per mesh, each texture decoded once |
| lowpoly OBJ import | 1,024 parts, textures scaled down to a side of 1,024 |
| lowpoly OBJ export | unpainted objects white, which the import reads back as unpainted |
| stdio glTF, `.glb` chunks | `clen > bytes.len() - pos`; the sum overflowed on wasm32 |

Laws: `🚪️io/🧪️tests/🔬️limits` of lowpoly with `limits.json`; each limit is read one step below and refused by name at one above. The overflow has no law: it cannot occur on a 64-bit test machine.

**The same hour in other plugins:** 113 files were overwritten by g1-m17 or g1-m21 on an older base or without one, 35 of them lack lines nobody removed knowingly. Looked through: no further limit among them. Left open, for the owners: nine React test suites are missing from the renderer's test configuration (`⚛️react/🧪️tests/🎚️config/🟦️.ts`, g1-m17, 23 December 22:14) although at least seven of the test files exist.
