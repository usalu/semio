# Print Report First-Pass Verification

The pinned repository Tectonic compiler built the authored German light report under its deterministic profile, with cached packages and the Print font search path. The probe used the existing Print reference projection for the report, bibliography, appendix, and image. The artifact has 12 A4 pages and is 50,785 bytes. The compile exited zero after TeX and bibliography reruns.

Poppler rendered all 12 pages and extracted the contents, results, appendix, indexes, and bibliography. On visual inspection, the anchor samples appeared inside their frames and the nested photo's colored bands filled its left slot without spilling below the arrangement row. The image inventory confirms five placements on page 5 and two on page 6, including a single nested placement. Pages 4, 8, 10, and 12 carry only the paper background. Page content was present on pages 1, 2, 3, 5, 6, 7, 9, and 11. The cover date is the deterministic epoch, as expected.

The direct first pass emitted an untagged PDF, underfull-box warnings, and the known Fontconfig diagnostic. This check covers the authored report and its static photo layout. Managed panel rasterization, compaction, dark edition, accessibility tagging, and publication receipt remain unverified. Generated PDF and twelve rendered pages reside under `🗑️generated/print-report-pass` while the ticket is active.

## Panel raster worker

The authored first pass emitted one panel, panel-1 on page 3. The original raster worker accepted the report PDF and its real panel manifest under both theme settings. Each output was a 435 × 680 PNG. The light crop was 25,750 bytes with SHA-256 b4546e79f2f6a478db9acfc815cd0ed77a8821bb69031ff7e4db681b207441f1. The dark crop was 26,247 bytes with SHA-256 f210e20204f8ff3d4f8434b0b2de33f6cae8cc07d0140a98f310be6f09f2ab35. Both were opened for visual inspection and showed the expected blur and distinct tints. The local worker check uses the light first-pass PDF for both tints. The dark template compile, panel reintegration, managed publication, and accessibility tagging remain pending.

## Dark first pass

The authored dark derivation and deterministic Tectonic compile exited zero after adding the working and output directories to TeX's explicit search paths, matching the managed compiler's search order. The initial local probe omitted those paths and could not find report.content.tex from the nested dark source. The 50,855-byte output contains 12 A4 pages. Poppler rendered all 12 and independently found the same seven image placements on pages 5 and 6. The dark paper, light text, photo frames, and nested image retained their intended positions in visual inspection. The dark first pass remains untagged. PDF compaction, panel reintegration, and managed publication still need verification.

## Panel reintegration and representation

The original panel worker rendered each theme from its own first-pass PDF. The expected 435 × 680 crop had SHA-256 b4546e79f2f6a478db9acfc815cd0ed77a8821bb69031ff7e4db681b207441f1 for light and e45bb148c020f52b72fd31181410051eb2a2662f0b771452510ecef6b3367724 for dark. The TeX panel readiness marker and corresponding image were staged under the authored job directory. Both second passes exited zero. Poppler independently counted 12 pages, the seven original photo placements, and one 435 × 680 panel image on page 3 for each output. Pillow reported that the pixel changes were confined to the declared panel bounds on page 3. All 11 other pages were pixel-identical before and after the second pass in both themes.

The production PDF compactor ran on both first-pass and final PDFs, reporting parse and image progress. It returned identical bytes and SHA-256 for each input. Final light and dark size was 75,043 and 73,759 bytes, respectively. These local runs exercise the same compiler, raster worker, TeX integration, and representation code as the publication pipeline. Graph-issued ownership, publication receipts, and PDF accessibility tags remain open.
