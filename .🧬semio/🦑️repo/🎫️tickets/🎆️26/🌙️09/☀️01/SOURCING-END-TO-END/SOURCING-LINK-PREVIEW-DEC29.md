# Managed Sourcing link preview — December 29

The staged proof already contains the authored Sourcing share image. The shared site's declaration had no image, so the managed publisher would generate Open Graph metadata without a share image for a new build.

Restored the original source path and bilingual description from the S26 declaration. The shared PNG is the same 297,820-byte, 1,200 × 630 image that appears in the verified Pages proof, with SHA-256 `44236299d5cf307781d8dccc20b00eb63e9de9256e546bf80edc55f3950fad32`. The managed site owner already reads that declared source and stages it under `share/preview.png`, where the publication inventory covers it.

The focused test first failed on the missing declaration. The final metadata suite passed six cases. PNGJS independently decoded the authored image dimensions and lol-html verified the emitted image link and localized alternative text. No Pages files were touched.
