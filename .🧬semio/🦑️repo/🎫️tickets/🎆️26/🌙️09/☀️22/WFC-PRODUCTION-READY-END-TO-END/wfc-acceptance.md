# WFC end-to-end verification

Every artifact passed the complete browser Fill journey in English and German. Each journey starts Fill, holds Pause, advances Step through three visibly different incomplete previews, resumes, renders a solution, retains the finished preview after dismissal, and aborts a later active run without editing the artifact or losing the prior preview. The authored setup and History checks are separate from the ephemeral solve.

| Artifact | English | German |
| --- | --- | --- |
| Bitmap | 50/50 (R10) | 50/50 (R10) |
| Grid2D | 43/43 (R8) | 43/43 (R8) |
| WFC2D | 46/46 (R10) | 46/46 (R10) |
| Grid3D | 44/44 (R8) | 44/44 (R8) |
| WFC3D | 45/45 (R9) | 45/45 (R8) |

The native R8 and R10 Cargo receipts contain the same 5,366 workspace Rust, manifest, contract and lock inputs. Exactly five changed, all in Bitmap editor/viewer production source. Those changes expose Pin Solution and publish its complete rendered result through bounded surface pages. R10 reproduced the latest Bitmap and WFC2D acceptance results. The WFC3D locale runs independently restore the same exact graph geometry.

## Persistent output

- Bitmap assembled 1,365,605 bytes of real Canvas2D scene data with 4,096 unique authored pins. Both locales reopened the same saved document and restored the exact full pin projection and physically painted pixels. The pin digest was 4ada28456b926cb739aa9b480ed4834e722df39e7ea3425870d70190a0f1b2ba. The rendered pixel SHA-256 was 9c72f88a011662e9b8c9af2a6141af24439e6a15d97fc9944e979b23fdf3b3ad.
- WFC2D restored the exact 256-slot public geometry digest 6b3d607010315d939b82d40497b026ec04d5537e5ada04471efdec101dd148d3 in both locales. WFC3D restored 80434f3d842698b37006694937f50ffa5ba577bc13bc00fcf90a73372b8a94b6. The checks also require real painted canvases, the exact reopened archive UUID and restored History.
- Bitmap native mounting independently verified one authored Pin Solution edit and all 4,096 coordinates and colors. A second native regression reconstructed all editor/viewer scene resource pages and checked exact geometry, colors and cache invalidation. The TypeScript suites passed 58 tests and 352 assertions, and the focused React addressed Canvas2D test passed separately. The independent Python framing check verified browser archives use the native two-field folder format. The desktop Store's native golden test also passed, reading that exact shared browser frame and respecting a newer document-pair event.

## Stock WebGPU backend

The stock WebGPU Graph3D browser smoke passed all 32 verdicts across English and German. Each run activated Fill through its public accessibility control, exposed an enabled Start, finalized all three slots and drew three instances in two draw calls. Both runs used independently verified renderer Wasm SHA-256 `4c9f0a1f48a92f57c91e299ad0a0418e94b79f4a4043f8928c74075c49ddb219`.

The WebGPU runner completed all verdict and byte checks, then needed interruption during Vite shutdown. The ticket runner now closes idle HTTP connections before server shutdown.

[Detailed verification and receipt hashes](📓️current-verification.md)
