import json
import re
import subprocess
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs"
text = source.read_text()
match = re.search(r"fn catalogue_example_fallback\([^\n]+\n(?:[^\n]*\n)*?}", text)
assert match, "production catalogue selection predicate is missing"
assert "catalogue_example_fallback(action, self.tools.registry.get(action).is_some(), self.tools.registry.get_command(action).is_some())" in text
assert 'validate_ui_dispatch_classification("command", action, command.semantics.execution.interactive_job)' in text
members = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/📨️action-dispatch/🦀️.rs").read_text()
assert "example_command_kind.or(reserved_kind)" in members, "command owner kind must be used at the action gate"
assert "example_command_kind.is_none()" in members, "only the undeclared fallback may bypass mode validation"
cases = json.loads((ticket / "🧫️example-routing.json").read_text())
output = ticket / "🗑️generated" / "example-route-check"
output.mkdir(exist_ok=True)
rust = 'const CATALOGUE_EXAMPLE_ACTION_ID: &str = "setActiveExample";\n' + match.group() + '\nfn main(){\n'
for case in cases:
    rust += 'println!("{}", catalogue_example_fallback(' + json.dumps(case["action"]) + ',' + str(case["declaredAction"]).lower() + ',' + str(case["declaredCommand"]).lower() + '));\n'
rust += '}\n'
(output / "main.rs").write_text(rust)
rustc = subprocess.check_output(["repo", "tools", "exec", "--light", "rustup", "--", "which", "rustc"], text=True).strip()
subprocess.run([rustc, str(output / "main.rs"), "-o", str(output / "check")], check=True)
actual = subprocess.check_output([str(output / "check")], text=True).splitlines()
expected = [str(c["catalogue"]).lower() for c in cases]
assert actual == expected, (actual, expected)
for case in cases:
    oracle = case["action"] == "setActiveExample" and not (case["declaredAction"] or case["declaredCommand"])
    assert oracle == case["catalogue"], case
print(f"Production Rust predicate and independent Python oracle: {len(cases)} cases passed")
