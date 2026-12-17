# Mounted Editor same-ID raster emission, 13 December

The staged Editor paired owner produced actual lane text for two generations of the same image asset and completed normal worker and source close. The bounded native run was `20261213T002316540Z-29552-w2cyt4`, with a managed 2048 MB reservation. It passed one test in 0.05 seconds. The source and runner are `editor-pair-same-id-emission-dec13.rs` and `run-editor-pair-same-id-emission-dec13.py`; the runner uses the guarded staged owner and the prior `pc` scene/paint assembly described by `editor-stable-pair-owner-dec13.md`. This is a staged/cache hybrid, not a fully source-coherent browser or product runtime.

The fixture reads complete UTF-8 lane pages from the actual same-owner `with_editor_visual` borrow. It uses layer `a`, asset `shared`, the same image geometry and transform in both generations, and changes the source pixel from red to blue. During the second job's first-lane pinned frontier, the old complete pair remained available unchanged with `current=false`. After publication, both lanes were current; the authored layer and asset IDs were unchanged and raster text differed. It finishes the second worker and closes both sources, asserting the old source reaches empty terminal ownership. The emitted file is only written after the complete test succeeds.

`🗑️generated/editor-pair-same-id-pixels-input-dec13.json` SHA-256 `25c5f74b00567adf93cfc53dde4f949814c2641662cb569f795e383cda4602ea` contains `{old:[layersText,rasterText],new:[layersText,rasterText]}`. Full native lane digests and revision data are in `🗑️generated/editor-pair-same-id-digests-dec13.json` SHA-256 `af96e509b25413824e0a7b95adc5df41fa98d62d7a15f70e2fa9b5ea391b2657`.

| Generation and page | UTF-8 bytes | SHA-256 | Native lane digest |
| --- | ---: | --- | ---: |
| Old and new layers | 180 | `6c9e640a8d8b21a557a8bbc6a778e2f3ebd8cd38eba15e4539c84bb0552a482a` | 5795835276976053951 |
| Old raster sources | 137 | `6578c1da5d52ff79ede1b98c23dc276ac12680c365efdaea35df4f246a31e403` | 18233591317123718801 |
| New raster sources | 137 | `7449edbbd8bf4b7b33423f6a224eac7254520ec52ac07534c138b63ccf81aeb1` | 11654265644173260884 |

The new separately linked test executable is 131,087,744 bytes, SHA-256 `a323dda8d5864885a8f4e147b807b91ab04229ac15204f33212aec5a551fa617`; the prior Editor executable remains intact. These are native owner outputs, not proof of browser page transport or pixels.
