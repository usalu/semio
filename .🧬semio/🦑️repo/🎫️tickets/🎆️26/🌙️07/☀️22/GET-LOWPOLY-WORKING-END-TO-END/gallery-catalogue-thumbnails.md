# Reusable catalogue thumbnails

All eight catalogue examples now use their own scene thumbnail in the shared tree icon slot. The images came from the existing native PNG exporter applied to the live authored examples. The native renderer captured each scene at 512 pixels square. The existing tree thumbnail encoder fits the cropped model into a transparent 16-pixel image. Each admitted data URL is 422 bytes, so the complete roster contributes 3,376 bytes of image URLs and requires no separate image requests. The ordinary icon is the fallback if a thumbnail cannot be admitted.

Native exporter build and render ran as `20261229T141336937Z-10539-gnipte` and `20261229T141432096Z-18499-11k0jv`. Independent PNG decoding checked the unique images, bounds, transparency and format. The catalogue owner wiring check failed before the consumer was added (`20261229T141606619Z-32242-7y9o85`) and passed with 42 assertions after integration (`20261229T141633114Z-36611-2jjn05`). The latest Chromium registry includes `catalogue-preview-images`, which checks the actual mounted image URL, decoded dimensions and accessible label for each row. Browser execution remains pending.

The thumbnail contact sheet is `🗑️generated/catalogue-thumbnails/proof.png` while the ticket is active.
