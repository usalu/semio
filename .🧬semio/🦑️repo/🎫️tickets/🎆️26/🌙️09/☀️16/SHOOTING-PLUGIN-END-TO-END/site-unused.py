"""✂️ Leaves the canvas font pack out of the static React site in the build copy: only the WGPU frame worker loads it. Component cores stay unpacked, because the site packer splits them itself. Usage: python3 -I <this file> <copy>; idempotent."""
import os, sys

path = os.path.join(sys.argv[1], "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts")
text = open(path, encoding="utf8").read()
old = '    { root: fontAssetPublicationRootV1('
new = '    ...(process.env.SEMIO_STATIC_SITE === "1" ? [] : [{ root: fontAssetPublicationRootV1('
if new not in text:
    if text.count(old) != 1 or text.count('owner: "infinite:fonts" },') != 1:
        sys.exit("anchor not found")
    os.remove(path)
    open(path, "w", encoding="utf8").write(text.replace(old, new).replace('owner: "infinite:fonts" },', 'owner: "infinite:fonts" }]),'))
text = open(path, encoding="utf8").read()
old = 'gzipComponentCores: gzipSiteCoresV1('
packed = 'gzipComponentCores: process.env.SEMIO_SITE_PACKED !== "1" && gzipSiteCoresV1('
if packed not in text:
    if text.count(old) != 1:
        sys.exit("packing anchor not found")
    os.remove(path)
    open(path, "w", encoding="utf8").write(text.replace(old, packed))
