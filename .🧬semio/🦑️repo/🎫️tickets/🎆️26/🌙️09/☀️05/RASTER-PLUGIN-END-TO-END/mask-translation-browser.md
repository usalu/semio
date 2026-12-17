# Unlinked Mask Translation Browser Check

The first attempt `20261213T081631811Z-33546-7v625k` matched the initial full RGBA baseline, then timed out before clicking Link mask to layer because its test locator assumed an input element. The accessible label locator fixed the probe.

Headed normal React 6173 run `20261213T081932503Z-40712-surjcg` passed. Public unlink preserved the full RGBA output and the layer transform. Mask X +3 and Y +2 shifted the partial 7 × 5 mask exactly. Sharp decoded every exported pixel and the independent full RGBA oracle matched after translation and each separate Undo and Redo; layer transform remained unchanged. The slider displayed 32 but the decoded mask alpha was 30, so the oracle used the independently measured alpha. This control timing observation is separate from the passing transform result.
