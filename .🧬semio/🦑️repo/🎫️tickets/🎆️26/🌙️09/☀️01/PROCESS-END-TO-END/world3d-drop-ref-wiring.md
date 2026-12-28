# World3d catalogue drop ref wiring

The mounted touch integration run `20261228T153008717Z-93609-o46u1z` failed five tests when the pointer-up hook dereferenced `pendingCelebrateCatalogueDropIdsRef`. The live scene creates the ref and the active utility returns it, but `useWorldPointerAndDrop` omitted it when destructuring and calling `useHandlePointerUpState`. The existing ref is now forwarded through both positions; no fallback or new state was introduced.

The exact solo `touch-integration-vitest.config.mjs` matrix passed 98/98 (`20261228T153108878Z-97405-cxakao`, one worker). No native build was run.
