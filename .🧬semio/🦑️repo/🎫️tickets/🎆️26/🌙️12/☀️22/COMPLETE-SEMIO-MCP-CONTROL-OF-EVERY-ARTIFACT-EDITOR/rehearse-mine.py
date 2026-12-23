"""🎭️ rehearse.py with the byte-payload and tree-walk steps added in their planned places: python3 rehearse-mine.py [--quick]."""
import os, sys
ticket = os.path.dirname(os.path.abspath(__file__))
source = open(os.path.join(ticket, 'rehearse.py'), encoding='utf-8').read()
added = "STEPS = dict([item for name, step in STEPS.items() for item in [(name, step)] + ([('walk', ['tree-walk/apply.py'])] if name == 'address' else [])] + [('bytes', ['byte-payloads/apply.py'])])\n"
assert source.count('ORDER = list(STEPS)\n') == 1
source = source.replace('.cache/native-mcp/rehearsal', '.cache/native-mcp/rehearsal-gateway').replace('    reset(written)\n', '    reset(written)\n    for path in subprocess.run([sys.executable, os.path.join(ticket, "tree-walk/apply.py"), "--list"], capture_output=True, text=True).stdout.split("\\n"):\n        if path.startswith("✏️s"):\n            os.makedirs(os.path.dirname(os.path.join(clone, path)), exist_ok=True)\n            shutil.copy2(os.path.join(copy, path), os.path.join(clone, path))\n')
sys.path.insert(0, ticket)
exec(compile(source.replace('ORDER = list(STEPS)\n', added + 'ORDER = list(STEPS)\n'), 'rehearse.py', 'exec'), {'__name__': '__main__', '__file__': os.path.join(ticket, 'rehearse.py')})
