# Draw release entry and recovery text verification

The Pages browser acceptance server now serves the entry document on the managed Python 3.14.4 runtime. The handler was assigning a `Path` to `SimpleHTTPRequestHandler.directory`, whose directory translation appends a slash to a string. That raised a TypeError when Chromium requested `/` and closed the connection. The regression reproduces the failure with a live HTTP request and now checks GET and HEAD for the entry, followed by the baseline-to-candidate switch and an unconditional manifest response even when both manifests have the same timestamp. The running acceptance job imports the helper when it opens the server.

The Draw Vite compiler and packer now require the document library's recovery translation JSON as an authored source. The Draw source-witness schema and independent Pages verifier enforce the same requirement. The Vite probe followed the library's real JSON import and compared the recorded length and SHA-256 with the current source bytes. Other unrelated imports were stubbed in that probe.

| Verification | Result | Run |
| --- | --- | --- |
| Python entry regression before the server fix | Reproduced the disconnect on GET / | `20261230T193959490Z-58830-jgikfp` |
| Python entry and upgrade regression after the fix | Passed | `20261230T194028046Z-84565-ls6mc8` |
| Pinned acceptance wrapper | 3 passed | `20261230T194028081Z-84564-voxjcc` |
| Vite required-source check before the update | Reproduced the missing recovery translation requirement | `20261230T193920562Z-15139-ngmg67` |
| Vite witness, startup and packer suites | 11 passed, 129 assertions | `20261230T194028208Z-84563-5fiwin` |
| Independent Pages source gate | 3 passed, including missing and stale recovery translations | `20261230T194028062Z-84562-64qs6n` |
| Isolated Vite build of current library and chooser source | Exact witness recorded for the clipboard and recovery JSON and both library file adapters | `20261230T194059950Z-15791-zhsmcj` |

The exact managed native and frontend build handles were still live in capacity admission at `20261230T194144818Z-67960-ia1l4j`. The candidate, browser acceptance, and Pages promotion remain outstanding.
