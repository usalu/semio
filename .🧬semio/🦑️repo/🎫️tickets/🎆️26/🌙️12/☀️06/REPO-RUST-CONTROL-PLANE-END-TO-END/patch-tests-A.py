import re,os
root="/Users/ueli/Documents/semio"
T=root+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/"
for p in filter(None,open(T+"example-stubs-A.txt").read().split("\n")):
    ex=os.path.dirname(os.path.dirname(os.path.join(root,p)))
    head=open(os.path.join(root,p)).read().split("\n")[0]
    rs=ex+"/🧪️tests/🧩️example/🦀️.rs"; ts=ex+"/🧪️tests/🧩️example/🟦️.ts"
    s=open(rs).read()
    s=re.sub(r'fixture_text!\("[^"]*"\)','fixture_text!("../../🖼️assets/🎮️.cmd.semio")',s)
    s=s.replace('assert!(text.len() > 8);','assert!(text.len() > 64, "cmd session must carry real steps");\n    assert!(text.starts_with("%s\\n"));\n    assert!(text.contains("setActiveExample"));'%head)
    open(rs,"w").write(s)
    s=open(ts).read()
    s=s.replace('expect(readFileSync(join(here, "../../🖼️assets/🎮️.cmd.semio"), "utf8").length).toBeGreaterThan(8);',
      'const text = readFileSync(join(here, "../../🖼️assets/🎮️.cmd.semio"), "utf8");\n    expect(text.length).toBeGreaterThan(64);\n    expect(text.startsWith("%s\\n")).toBe(true);\n    expect(text).toContain("setActiveExample");'%head)
    open(ts,"w").write(s)
