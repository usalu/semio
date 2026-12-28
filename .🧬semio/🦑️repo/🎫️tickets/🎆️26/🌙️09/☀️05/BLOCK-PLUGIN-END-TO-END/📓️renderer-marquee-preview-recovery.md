# Renderer marquee and component-preview recovery

The binary picker link found missing Paint2D marquee and World3D component-preview-group modules. The marquee child was recovered byte-for-byte from g1-m18 with an exact importer match (`49053c8680e4…` parent, `dc1057d00074…` child; `20261227T163126526Z-58736-ngty9n`). Other checked peers with the same parent lacked it.

The World child was recovered byte-for-byte from g1-m11 (`dabf2329ac3a…`). Its parent has a separate visual-barrier refactor absent locally; the actual group construction expression and all consumed methods match the live importer, and the child has no imports. The source comparison and guarded installation are in `20261227T163214099Z-61276-c7l0bq` and `20261227T163247380Z-62793-2gf28n`.

The neutral `🔣️renderer-extractions.json` fixture and `🧪️renderer-extractions.test.ts` exercise the real recovered functions. Ajv validates the fixture, Three.js independently checks the marquee distances, and the group test checks staged atomic publication and stale-work disposal. The focused run passed 2 tests and 17 assertions (`20261227T163351100Z-65738-434qcf`). A fresh full browser link remains the release owner's proof.
