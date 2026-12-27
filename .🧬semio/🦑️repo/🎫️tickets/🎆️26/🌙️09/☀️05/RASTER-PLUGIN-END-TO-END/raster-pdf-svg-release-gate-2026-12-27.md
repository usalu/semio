# Raster PDF and SVG release gate

Raster's app assembly registers the export-format commands as transfer shell commands, and its export contract publishes both downloads. Their labels are **Export SVG** and **Export PDF**. SVG's serializer embeds the visible composite as an image. PDF's serializer writes one image XObject on one page at one point per canvas pixel.

The new ticket-only browser scenario imports a nonconstant opaque 512 × 512 fixture through the real File picker, then downloads both files through the real File menu. The small JSON fixture specifies a repeating colour tile; the full image matches the default canvas size. parse5 checks an SVG image element and Sharp independently renders every pixel. PDF.js checks one page, its dimensions, the image transform and decoded XObject pixels. This is an opaque fixture: transparency and more complex layered compositing are not covered by this particular case.

The release runner includes the new scenario. Local oracle test run `20261227T001118280Z-51177-bx9prh` passed an independently assembled PDF and Sharp-generated SVG, and rejected changed PDF pixels and an empty SVG. Runner import passed in `20261227T001023485Z-44746-0xd5dz`. No compiler or live browser release run was started; actual downloads must pass on the forthcoming built site.
