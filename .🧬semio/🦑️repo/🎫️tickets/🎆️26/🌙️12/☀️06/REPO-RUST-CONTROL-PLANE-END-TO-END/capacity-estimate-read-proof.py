import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


compiler, sdk = map(Path, sys.argv[1:])
repo = Path.cwd()
status = repo / ("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
                 "🏗️build/🌡️host-capacity/⌨️command/📋️status")
cases = json.loads((status / "🧪️tests/estimates.json").read_text())
generated = Path(__file__).parent / "🗑️generated"
assert generated.is_dir() and compiler.is_absolute() and sdk.is_dir()
with tempfile.TemporaryDirectory(prefix="capacity-estimates-", dir=generated) as work:
    directory = Path(work)
    source, binary = directory / "probe.rs", directory / "probe"
    module = json.dumps(str(status / "arguments.rs"), ensure_ascii=False)
    source.write_text(f"""
#[path = {module}]
mod arguments;

fn main() {{
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mode = arguments::status_arguments(&args).unwrap();
    let mut reads = 0;
    let report = mode.estimate_store(|| {{ reads += 1; "estimate store" }});
    assert_eq!(report.is_some(), reads == 1);
    println!("{{reads}}");
}}
""")
    environment = dict(os.environ, SDKROOT=str(sdk))
    subprocess.run([compiler, "--edition=2024", "-o", binary, source], env=environment, check=True)
    for case in cases:
        expected = case["estimateReads"]
        argv = case["args"]
        oracle = json.loads(subprocess.check_output(
            ["bun", "-e", 'console.log(JSON.stringify(Number(Bun.argv.slice(2).includes("--json"))))',
             "--", *argv], text=True,
        ))
        actual = int(subprocess.check_output([binary, *argv], text=True))
        assert actual == oracle == expected, (argv, actual, oracle, expected)
print(f"Exact Rust capacity mode and independent Bun oracle agreed on {len(cases)} estimate read counts.")
