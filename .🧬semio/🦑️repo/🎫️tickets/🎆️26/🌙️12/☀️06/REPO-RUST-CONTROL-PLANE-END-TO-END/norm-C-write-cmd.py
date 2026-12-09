import glob, os
R = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
S = {
 "en1990": ("high-consequence-office", "the high-consequence office"),
 "din18599": ("demo", "the demo building"),
 "en1997": ("demo", "the demo geotechnical model"),
 "din16798": ("compliant-office", "the compliant office"),
 "en1991": ("de-office-compliant", "the compliant German office"),
 "en1992": ("compliant-office-frame", "the compliant office frame"),
 "vdi3805": ("demo", "the demo ventilation system"),
 "iso16757": ("demo", "the demo catalogue"),
 "en1993": ("heb240-compliant", "the compliant HEB 240 frame"),
 "en1994": ("composite-bridge-girder", "the composite bridge girder"),
 "din4108": ("demo", "the demo envelope"),
 "en1996": ("loadbearing-wall", "the loadbearing masonry wall"),
 "en1995": ("glulam-footbridge", "the glulam footbridge"),
 "en1999": ("aluminium-roof-purlin", "the aluminium roof purlin"),
 "en1998": ("seismic-rc-frame", "the seismic RC frame"),
}
VERBS = '["setActiveExample", "evaluateUnits"]'
for k, (ex, what) in S.items():
    a = glob.glob(f"{R}/*{k}")[0]
    d = f"{a}/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples/🎬️demo-session"
    assert os.path.isdir(d), d
    text = f"""semio norm.{k}.cmd v1
# Demo session: load {what}, then re-run every check unit
action=demo
exampleId={ex}
steps=[
  setActiveExample exampleId={ex}
  evaluateUnits reason=manual
]
actor=example
started="0"
"""
    open(f"{d}/🖼️assets/🎮️.cmd.semio", "w").write(text)
    assert len(text.encode()) > 64
    open(f"{d}/🧪️tests/🧩️example/🦀️.rs", "w").write(f"""#[semio_framework_async_macros::async_test]
async fn primary_asset_is_a_replayable_command_session() {{
    let text = include_str!("../../🖼️assets/🎮️.cmd.semio");
    assert!(text.len() > 64);
    assert!(text.starts_with("semio norm.{k}.cmd v1\\n"));
    assert!(text.contains("\\nsteps=[\\n"));
    assert!(text.contains("\\nexampleId={ex}\\n"));
    let steps: Vec<&str> = text.lines().skip_while(|line| *line != "steps=[").skip(1).take_while(|line| *line != "]").map(str::trim).collect();
    assert!(steps.len() >= 2);
    assert_eq!(steps[0], "setActiveExample exampleId={ex}");
    for step in steps {{
        let verb = step.split_whitespace().next().expect("verb");
        assert!({VERBS}.contains(&verb), "unknown verb {{verb}}");
    }}
}}
""")
    open(f"{d}/🧪️tests/🧩️example/🟦️.ts", "w").write(f"""import {{ readFileSync }} from "node:fs";
import {{ dirname, join }} from "node:path";
import {{ fileURLToPath }} from "node:url";
import {{ describe, expect, it }} from "bun:test";
const here = dirname(fileURLToPath(import.meta.url));
describe("demo-session", () => {{
  it("ships a command session with real steps", () => {{
    const text = readFileSync(join(here, "../../🖼️assets/🎮️.cmd.semio"), "utf8");
    expect(text.length).toBeGreaterThan(64);
    expect(text.startsWith("semio norm.{k}.cmd v1\\n")).toBe(true);
    expect(text).toContain("\\nsteps=[\\n");
    expect(text).toContain("\\nexampleId={ex}\\n");
    const lines = text.split("\\n");
    const steps = lines.slice(lines.indexOf("steps=[") + 1, lines.indexOf("]")).map((line) => line.trim());
    expect(steps[0]).toBe("setActiveExample exampleId={ex}");
    expect(steps[1].split(" ")[0]).toBe("evaluateUnits");
  }});
}});
""")
    print("ok", k)
