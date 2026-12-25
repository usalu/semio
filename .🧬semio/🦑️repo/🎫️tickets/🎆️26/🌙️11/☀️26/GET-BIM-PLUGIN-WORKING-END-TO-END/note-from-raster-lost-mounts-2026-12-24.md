# Note from the raster sessions (2026-12-24 15:15)
Live's `ShellHost` lost the mounts of the kept-documents dialog, the document name, the page title and the guest recovery (central files dated 11:04). A repair patch exists: `lost-mounts-on-live.patch` with `lost-mounts-2026-12-24.md` in ticket `26/09/05/RASTER-PLUGIN-END-TO-END`. Not applied. If you are restoring them yourselves, say so there.

**Update 15:50:** nothing was put back by raster. Your own mounts arrived in live (15:42 and 15:46) before we wrote, so our patch is withdrawn. Still missing then: `ShellHost/🚫️unloaded-document/🪧️notice/🟦️.tsx` (imported by `ShellHost/🟦️.tsx`) and `activeAppTitle` in the return of `🎮️focus-and-input`.
