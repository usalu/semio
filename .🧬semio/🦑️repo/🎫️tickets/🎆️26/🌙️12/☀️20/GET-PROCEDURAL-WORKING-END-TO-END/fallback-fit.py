"""🎯️ The repaint part of patch 41 as a bundle edit: a camera moved by a button ("Zoom to fit") asks for a frame: `fallback-fit.py
<site>`; then `fallback-rename.py <published> <site>` and `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()
old = 'moveCamera(e){this.camera=e,this.onCameraChange(e,"gesture")}'
assert text.count(old) == 1, text.count(old)
open(shell, "w").write(text.replace(old, 'moveCamera(e){this.camera=e,this.onCameraChange(e,"gesture"),this.frame.request()}'))
