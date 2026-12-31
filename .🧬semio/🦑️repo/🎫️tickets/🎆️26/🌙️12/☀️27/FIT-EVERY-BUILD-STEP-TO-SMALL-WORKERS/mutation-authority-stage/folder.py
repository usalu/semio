"""📦️ crate-folder.py of the change-sets ticket for a tree that already has the split authority: its macro-files.py still names the one projection
file, so the same program runs here with that list mended in memory (the common file and the shard of every mutation root of a deriving source,
with the shards of its component sources). Same arguments as crate-folder.py."""
import glob, os, sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
FOLDER = glob.glob(HERE[: HERE.index("/.🧬semio/")] + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*")[0]
macros = open(FOLDER + "/macro-files.py", encoding="utf8").read()
tool = open(FOLDER + "/crate-folder.py", encoding="utf8").read()


def mend(text, old, new):
    assert text.count(old) == 1, ("the tool changed, mend this wrapper", old)
    return text.replace(old, new)


macros = mend(macros, 'AUTHORITY=D+"🔣️mutation-authority.json"', 'AUTHORITY=D+"🗂️mutation-authority/🔣️.json"')
macros = mend(macros, '    docs=[]\n    for r in trees:\n', '''    docs=[]
    for r in trees:
        own=[r]
        while own:
            m=own.pop();shard=D+"🗂️mutation-authority/🧬️"+__import__("hashlib").sha256(m.encode()).hexdigest()[:16]+".json";want(shard)
            if isfile(shard):own+=json.loads(read(shard))["mutationAggregateSources"] or []
''')
mended = os.path.expanduser("~/.local/share/semio/mutation-authority-macro-files.py")
open(mended, "w", encoding="utf8").write(macros)
tool = mend(tool, 'os.path.dirname(os.path.abspath(__file__))+"/macro-files.py"', repr(mended))
exec(compile(tool, FOLDER + "/crate-folder.py", "exec"), {"__file__": FOLDER + "/crate-folder.py", "__name__": "__main__"})
