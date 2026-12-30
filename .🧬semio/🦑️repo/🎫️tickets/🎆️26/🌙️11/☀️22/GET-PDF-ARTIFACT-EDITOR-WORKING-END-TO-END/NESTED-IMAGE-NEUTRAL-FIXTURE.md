# Nested-image extraction fixture

`nested-image-neutral.py` hand-assembles the PDF and generates its expected ZIP and JSON manifest under `🗑️generated/nested-image-neutral/`. Running the script with an actual archive path additionally validates its exact ordered member names, PNG format, dimensions and every decoded RGBA pixel. The expected ZIP is an independent Pillow encoding; byte-for-byte PNG/ZIP compression is deliberately not required.

The page's first PDF operation (index 0) is a blue RGB 2×3 inline image. It then invokes `/Outer`, whose form invokes `/Inner`. The first operation in `/Inner` (index 0) is an image XObject named by the raw PDF name bytes `2#C3#973`, decoded by pypdf as `/2×3`; the resource belongs only to the inner form and contains one green RGB pixel. The next *image* operation is a red RGB 1×1 inline image, followed by another invocation of the same named green XObject. Save/matrix/restore operations position the latter two; they are not adjacent numeric PDF operation indices. The first page inline and the first inner named image deliberately share their respective local operation index 0. The repeated named resource should be deduplicated.

Expected archive in traversal order:

| Member | Pixels |
| --- | --- |
| `image-1-page-1.png` | 2×3, all RGBA `(0,0,255,255)` |
| `image-2-page-1.png` | 1×1, RGBA `(0,255,0,255)` |
| `image-3-page-1.png` | 1×1, RGBA `(255,0,0,255)` |

Run 20261228T180448739Z-67344-ruxkso verified operation order, form resource scope, decoded name, dimensions and raw RGB bytes using pypdf. MuPDF at 4× independently sampled blue, first green, red, repeated green and white background at separate positions with exact expected RGB. The script checked the generated expected ZIP with Pillow. This validates the fixture and oracle, not the current product extraction implementation.
