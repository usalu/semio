# World3dHost held input check

The live `🚦️held-input/🟦️.ts` appeared during concurrent work. Its bytes match the retained cut at `/Users/ueli/.l/3f08/c/150b2e7cf007`; the live and retained `World3dHost/🟦️.tsx` callers also match, and both import this exact leaf. No file was restored or overwritten by this check.

A focused Bun import of the live TypeScript module resolved its dependencies and confirmed `useWorld3dHeldInputV1` is exported as a function (repo run `20261228T110330938Z-54417-n0lpa8`). This validates module resolution, not interactive behavior or the full build.
