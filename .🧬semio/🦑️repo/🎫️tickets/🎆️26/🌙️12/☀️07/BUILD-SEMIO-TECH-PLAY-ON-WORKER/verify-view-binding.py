"""🔗 Exercise the live view binding predicate against a language-neutral fixture."""

import json
import re
import subprocess
import sys
from pathlib import Path


def verify(owner, output):
    cases = json.loads(Path(__file__).with_name("view-binding-cases.json").read_text())
    method = re.search(r"^    pub fn is_bound_to\([^\n]+\n.*?^    }", owner.read_text(), re.M | re.S)
    if method is None:
        raise ValueError("View binding predicate missing")
    checks = []
    for row in cases:
        view, address, bound = row["view"], row["address"], row["bound"]
        if (tuple(view) == tuple(address)) != bound:
            raise ValueError(f"Fixture expectation differs from Python tuple equality: {row}")
        values = ["None" if value is None else f"Some(String::from({json.dumps(value)}))" for value in view]
        args = ", ".join(json.dumps(value) for value in address)
        expected = "true" if bound else "false"
        checks.append(
            f"let view = ViewModel {{ window_id: {values[0]}, active_window_kind_id: {values[1]} }};\n"
            f"assert_eq!(view.is_bound_to({args}), {expected});"
        )
    output.mkdir(parents=True, exist_ok=True)
    source = output / "view-binding-check.rs"
    executable = output / ("view-binding-check.exe" if sys.platform == "win32" else "view-binding-check")
    source.write_text(
        "struct ViewModel { window_id: Option<String>, active_window_kind_id: Option<String> }\n"
        "impl ViewModel {\n" + method.group() + "\n}\nfn main() {\n" + "\n".join(checks) + "\n}\n"
    )
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", str(source), "-o", str(executable)], check=True)
    subprocess.run([str(executable.resolve())], check=True)
    print(f"{len(cases)} view binding cases passed in Rust and Python")


if __name__ == "__main__":
    verify(Path(sys.argv[1]), Path(sys.argv[2]))
