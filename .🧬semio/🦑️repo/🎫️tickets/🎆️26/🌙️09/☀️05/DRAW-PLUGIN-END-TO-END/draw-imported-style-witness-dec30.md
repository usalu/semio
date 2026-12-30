# Draw imported stylesheet freshness

A real Vite build emitted colors from an authored CSS import that did not appear in the existing source witness. The failing fixture identified `palette.css` as the omitted input.

The observers now collect concrete authored CSS paths from Vite's watch-file list after main and worker transforms. They reject a stylesheet reported as changed since build start or changed during its witness read, and check its digest again before writing the witness. The release pack verifies that digest against the current workspace. This uses the resolved dependencies already reported by Vite and Tailwind without scanning the full workspace. Tailwind scanner globs and non-CSS inputs consumed only by those scans remain outside this check.

Four focused tests passed with the owned Tailwind adapter. The fixture verifies the imported file is recorded when stable and refuses a change to it during compilation. The independent controlled staging fixture also refused promotion when the imported stylesheet changed during staging, then passed its release inventory and temporary installed-byte checks with the original input.

The [portable image browser probe](draw-portable-image-browser-probe-dec30.md) now checks an exact release and compares retained blob bytes across import and reload. Its controlled oracle and release fences passed. The [archive custody integration](browser-custody-integration-audit-dec30.md) and positive live browser verification remain open. The canonical build producers were still live in host memory admission.
