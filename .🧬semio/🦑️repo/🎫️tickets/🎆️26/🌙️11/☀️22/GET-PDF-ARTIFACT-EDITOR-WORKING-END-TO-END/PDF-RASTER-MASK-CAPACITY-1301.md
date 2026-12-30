# Fallible raster masks and rectangular coverage

PNG export now propagates capacity failures from mask storage, temporary row coverage, crossing records, and clip-mask stack growth. It clears partial output and reports the English or German memory message. The thumbnail caller omits its image when it cannot complete painting. Unsupported image data keeps its existing distinct failure. These changes do not cover every geometry allocation, external runtime allocation, or host overcommit event.

- The pre-change subprocess aborted when its allocator refused a 32-byte mask allocation (managed run `20261228T125043553Z-81651-wkzipq`).
- The mounted extracted mask and export controls passed injected allocation failures and retry (`20261228T125747615Z-20755-kqu8q3`, `20261228T125403941Z-1257-8o6fcz`). Prepared-layer cursor and thumbnail budget controls passed separately (`20261228T125454881Z-6160-dhibqz`, `20261228T125153483Z-87994-hjrdqz`).
- The mounted rectangular path matched the old scanline coverage for 1,800 deterministic randomized shapes. In an isolated loop of forty 1,024 × 1,024 masks, the old path took 130.4 ms and the direct path took 12.8 ms (`20261228T130054248Z-37018-13nt1o`). The independent SQLite formula matched all five canonical geometry vectors, including half-open sample boundaries and clip bounds (`20261228T130112184Z-38622-995751`).
- Isolated mask, export-controller, and PNG output transfer excerpts compiled to Wasip2 metadata (`20261228T130112185Z-38621-prebgd`). The exact structure walker independently passed its native and Wasip2 checks (`20261228T130054255Z-37019-s8nx9o`).

At 13:00 UTC, the release had no Cargo compile markers, site, capture, or seal. Admission was continuing to request 1,792 MiB, and the watcher remained live. The published proof build was unaffected. The revised browser and complete crate checks are still pending.

## Curve flattening

The raster now uses four stack points for interpolation and gathers the two optional controls without a heap allocation. The contour buffer is still owned by the caller. The pre-change control recorded 79,172 internal allocations across 4,096 deterministic transformed segments (managed run `20261228T130237576Z-46111-ibywq3`). The mounted control reported zero and matched the old coordinates bit for bit (`20261228T130301569Z-48359-e78xnv`). Three language-neutral line, quadratic, and cubic cases also matched an independent SQLite Bernstein-polynomial oracle (`20261228T130301575Z-48361-2m4ihu`).

## Browser acceptance fixture

The strict PNG browser journey now requires a clipped magenta Bézier in the successful export, alongside the existing blue rectangle and the refusal for the unsupported image on page two. Pypdf verifies the input rectangle clip and cubic operator. PyMuPDF independently checks filled and blank pixel samples on the input, the saved PDF, and the downloaded PNG. The reference fixture passed (`20261228T130438970Z-56349-nfwg4f`). The sealed evidence validator rejected both missing vector samples and a filled pixel outside the clip after the red control (`20261228T130407115Z-53904-6yf5hy`, `20261228T130510896Z-59406-83zfog`). The sealed editor journey remains queued.

## Contour storage failures

The raster now checks allocation for the contour list, starting point, sampled curve points, and closing point. Fill, clip, and glyph contour construction propagate the same capacity error used by mask storage. The former path aborted on a refused 16-byte allocation (`20261228T130858450Z-79019-7t24za`). The updated exact extraction returned the typed fault at all four allocation positions and rendered identical geometry on retry (`20261228T130921795Z-81145-dgiqtd`). The bit-for-bit curve check continued to pass (`20261228T130921794Z-81142-k9et30`). These checks cover contour storage; stroke tessellation and glyph generation have other allocation sites.

## Dashed strokes

The old raster silently dropped the 4,097th dash, even when it contributed visible pixels (`20261228T131057139Z-89503-tnbqyr`). The updated raster draws a complete stroke at the exact 4,096-run boundary and returns a localized complexity fault if another run would be required. The exporter clears partial documents and suggests SVG. It skips contour outlines entirely outside the viewport or clipping bounds with a conservative margin for caps and miter joins. The optimization does not clip the parts of a long contour that cross the viewport.

Seven neutral cases passed the SQLite interval-count oracle, and Pypdf and PyMuPDF proved the final visible dash in a natural PDF (`20261228T131252899Z-99597-wya38j`). The mounted stroke extraction passed exact threshold, cross-segment phase, viewport exclusion and limit refusal (`20261228T131404047Z-5851-ai5qvx`). The mounted export routing passed partial-output cleanup and English/German faults (`20261228T131404052Z-5850-5cfh4r`). Mask and curve checks remain green. The dashed fixture has no completed editor browser run yet.

At 13:10 UTC the published proof still returned HTTP 200 and matched the clean Pages checkout byte for byte (`20261228T131025555Z-86580-uzar24`). At 13:13 UTC the revised release and native check were still waiting without a site or seal (`20261228T131359181Z-5632-az2b8h`).
