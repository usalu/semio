"""🧪 Exercise the production whole-result admission predicate against the shared fixture."""
import json,re,sys
from pathlib import Path

owner,fixture,destination=map(Path,sys.argv[1:])
condition=re.search(r"if part\.parts == 0 \{\s*return \(([^\n]+)\)\.then",owner.read_text())
assert condition, "Whole-result predicate missing"
cases=json.loads(fixture.read_text())["wholeDelivery"]
rows=",\n".join(f"    ({item['part']}, {item['first']}, {item['count']}, {str(item['accept']).lower()})" for item in cases)
destination.write_text(f"""struct Part {{ part: usize, first: usize }}
fn main() {{
    let cell_count = 9;
    for (index, first, count, expected) in [
{rows}
    ] {{
        let part = Part {{ part: index, first }};
        let end = first + count;
        assert_eq!((end <= cell_count && {condition[1]}), expected, "part {{index}}, range {{first}}..{{end}}");
    }}
}}
""")
