""" Test copies only: lets a page raise a guest trap. python3 -I inject-trap.py <copy>/src patches every materialized shard worker so that a
turn message carrying `semioInjectTrap` throws a WebAssembly.RuntimeError where the guest's own would surface. """
import glob, os, stat, sys

anchor = 'if (actor.terminalPoll) throw new Error("actor-poll.terminal");\n'
for path in glob.glob(os.path.join(sys.argv[1], ".cache/b/p/m/browser/prototype/**/🟨️shard-worker.js"), recursive=True):
    text = open(path, encoding="utf-8").read()
    if "semioInjectTrap" in text:
        continue
    assert text.count(anchor) == 1, path
    os.chmod(path, os.stat(path).st_mode | stat.S_IWUSR)
    open(path, "w", encoding="utf-8").write(text.replace(anchor, anchor + '        if (msg.semioInjectTrap) throw new WebAssembly.RuntimeError("injected trap");\n'))
    print(path)
