# Cargo lock and release capture

The 06:32 UTC release preparation stopped before producing a source capture. Cargo refused the hub lockfile because the GLTF viewer package identity was listed three times. The three complete package entries were identical. The scoped edit removed the two extra copies while keeping the dependency list and all other entries intact, receipt `20261227T063408425Z-96169-p65txx`.

Python's TOML parser subsequently found 5,210 unique package identities, including one GLTF viewer entry, receipt `20261227T063422392Z-98134-0yqpe7`. The workspace limits check then found four live manifest-to-lock dependency changes. The canonical release preparation retry owns that lock refresh. A second lock regeneration was not launched in parallel.

The retry also encountered the live Node source loader's missing JSX sibling. The tool reported a source-edit window and retried. The sibling arrived through the ongoing shared work, and direct imports of both the JSX compiler and its loader then passed, receipt `20261227T063558413Z-14938-ifjemy`. The retry reached native source preparation. The previous verified source capture remains available.
