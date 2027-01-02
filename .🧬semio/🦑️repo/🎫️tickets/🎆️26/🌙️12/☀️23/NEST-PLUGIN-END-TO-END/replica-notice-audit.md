# Replica notice audit

The notice `.cache/f/agents/inbox/35af8f0132be502a.json` identifies losing and winning hash prefixes at 18:25. Current local SHA-256 values exactly match both *losing* versions: 3D editor tests `1a95b3958b4c97c8b7d93645d9dd67d906e9ca2668447db93e7443f2d947a8cb`, and mesh engine `663347f7ca595016222e14e19eb153d273cc52fa3da4ed9050ab26692f326038`. Therefore no logic in those losing files is absent locally, but this does not establish whether independent winner changes are present.

The current 3D tests include active stock and target quantity, pin preservation, deletion, drag, solver previews, linked meshes and target geometry. The current mesh engine includes primitive and indexed geometry constructors. This is a source inventory only, not a successful test or semantic comparison.

Local `.cache/f/lost/*/.lost.json` records did not identify either exact file. The supported fleet mesh help offers `read` and `lost`, but no read-version verb; the authorized peer checked was unreachable. The two winning contents were not authenticated or compared. No files were restored and no builds run.
