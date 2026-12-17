"""🧪 Exercise both peer mounted parent regression paths."""
from pathlib import Path
import sys
ticket = Path(sys.argv[1]).resolve()
runner = ticket / "run-artboard-owned-native-dec12.py"
body = runner.read_text()
a = '"draw-artboard-paired-lane-dec12.zip"'
assert body.count(a) == 3
body = body.replace(a, a + ',"draw-mounted-peer-parent-dec13.zip","draw-editor-mounted-peer-test-dec13.zip"')
a = '    code += (ticket/"artboard-owned-peer-cases-native-dec12.rs").read_text()'
assert body.count(a) == 1
body = body.replace(a, a + '\n    code += (ticket/"mounted-peer-parent-native-dec13.rs").read_text()\n    code += (ticket/"viewer-shared-raster-scale-native-dec12.rs").read_text()\n    code += (ticket/"mounted-editor-projection-native-dec13.rs").read_text()')
insertion = "needle = '    tests.write_text(code)'\nassert code.count(needle) == 1\ncode = code.replace(needle, \"\"\"    if archive.name.startswith(\"draw-editor-mounted-peer\"):\n        fixture = scene / \"🖼️asset/🧪️tests/🔣️.json\"\n        assert hashlib.sha256(fixture.read_bytes()).hexdigest() == \"41bbfcb4cca9477ff413e6f060654340971fe64859a6ef9c990e5da905409a47\"\n        owner = private / \"🖼️candidate-assets/🦀️.rs\"\n        module = owner.read_text()\n        relative = 'include_str!(\"../../🖼️asset/🧪️tests/🔣️.json\")'\n        assert module.count(relative) == 1\n        owner.write_text(module.replace(relative, 'include_str!(\"' + str(fixture) + '\")'))\n\"\"\" + needle)\n"
finish = "exec(compile(code, str(runner), \"exec\"), {\"__name__\":\"__main__\"})"
assert body.count(finish) == 1
body = body.replace(finish, insertion + finish)
exec(compile(body, str(runner), "exec"), {"__name__":"__main__"})
