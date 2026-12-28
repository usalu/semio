# Inspector thumbnail preview

PNG cache misses now decode, resize and encode without holding the shared cache mutex, then recheck the key before inserting so concurrent misses share the winner. Base64 JPEG and WebP URIs above the 48 KiB pass-through threshold are recognized from 16 encoded prefix bytes and the final padding width. A valid suffix decodes to an oversized JPEG or WebP, so neither that nor an invalid suffix produces a thumbnail. The preflight leaves unknown or PNG signatures to the original decoder. MIME labels do not affect the signature check.

Node Buffer generated a neutral 40-case fixture covering both image formats, PNG, unknown data, the threshold, all padding widths and invalid data. Authored Rust tests compare results against the original full decode and exercise concurrent cache misses. Node generation and Rust syntax parsing passed; native tests were not run.
