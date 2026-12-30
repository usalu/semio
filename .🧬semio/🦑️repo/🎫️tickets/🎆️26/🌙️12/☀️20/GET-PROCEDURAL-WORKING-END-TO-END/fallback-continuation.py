"""🧷️ The correction of an already edited bundle: a rejection read in a continuation turn keeps the earlier turns' effects even when that
turn carried none: `fallback-continuation.py <site>`; then `fallback-rename.py <published> <site>` and `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()
old = "const d=rtK.get(c);if(!d)throw c;rtK.delete(c);throw rtKeep(c,[...e.flatMap(f=>f.effects).filter(f=>!EVe(f)),...d])"
assert text.count(old) == 1, text.count(old)
open(shell, "w").write(text.replace(old, "if(!MVe(c))throw c;const d=rtK.get(c)??[];rtK.delete(c);throw rtKeep(c,[...e.flatMap(f=>f.effects).filter(f=>!EVe(f)),...d])"))
