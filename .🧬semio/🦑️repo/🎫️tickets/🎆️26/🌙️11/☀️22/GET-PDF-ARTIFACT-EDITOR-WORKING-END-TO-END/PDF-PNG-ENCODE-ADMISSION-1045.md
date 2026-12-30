# Synchronous PNG admission and scratch allocation

The batch PNG encoder now refuses zero-width or zero-height RGBA before assembly. It calculates the adaptive scanline extent with checked arithmetic and makes the full filtered buffer and reusable row scratch fallible. Gray16 also refuses failure to allocate its packed sample buffer. Existing encoded bytes and filter choice are preserved for valid images.

The focused witness reported invalid zero-width RGBA as accepted before the change (20261228T104409549Z-7482-criq0o). Nine actual source admission cases passed with the independent SQLite predicate and forced allocation failures for filtered data, row scratch and gray16 packing (20261228T104529492Z-15370-w27weq). Five scanline reference cases passed without changing the existing allocation counts (20261228T104529515Z-15368-2hen35). All three complete valid PNGs matched the saved reference byte for byte and verified against independent zlib unpacking, CRC and sample reconstruction (20261228T104529505Z-15369-9yl1f2).

The batch encoder still holds all filtered rows. This change covers admission and scratch allocation. Output growth, full compression scheduling, browser export and the native package still need further work or verification. The separately developing 4 KiB PngEncodeJob stream has different encoding characteristics and is not used by the current PDF export call.
