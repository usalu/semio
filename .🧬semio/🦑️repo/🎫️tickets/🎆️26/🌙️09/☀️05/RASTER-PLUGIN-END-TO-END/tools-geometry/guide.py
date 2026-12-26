import pathlib,json,sys,difflib
T="/private/tmp/l2n/"
D="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️tools/"
edits={}
def edit(rel,f):
    old=(pathlib.Path(T)/(D+rel)).read_text(encoding='utf-8'); new=f(old); assert new!=old,rel
    (pathlib.Path(T)/(D+rel)).write_text(new,encoding='utf-8'); edits[D+rel]=(old,new)
def src(s):
    a='viewport.height / 2].join(" ")})`;'; assert s.count(a)==1
    return s.replace(a,'viewport.height / 2].join(", ")})`;')
edit("🟦️.ts",src)
def fx(s):
    case='"guides": [\n    { "matrix": [1, 0, 0, 1, -256, -256], "camera": { "x": 0, "y": 0, "zoom": 1 }, "viewport": { "width": 737, "height": 710 }, "transform": "matrix(1, 0, 0, 1, 112.5, 99)" },\n    { "matrix": [2, 0, 0, 2, 10, 20], "camera": { "x": 4, "y": 6, "zoom": 0.5 }, "viewport": { "width": 100, "height": 80 }, "transform": "matrix(1, 0, 0, 1, 53, 47)" }\n  ],\n  '
    i=s.index('"'); return s[:i]+case+s[i:]
edit("🧪️tests/🔣️.json",fx)
def ts(s):
    s=s.replace("alignSource, ","alignSource, guideGeometry, ",1)
    return s+'''
test("layer placement is one transform that CSS and SVG both accept", () => {
  for (const row of fixture.guides) {
    const transform = guideGeometry(row.matrix, row.camera, row.viewport);
    expect(transform).toBe(row.transform);
    expect(transform).toMatch(/^matrix\\((-?[\\d.e+-]+, ){5}-?[\\d.e+-]+\\)$/);
  }
});
'''
edit("🧪️tests/🟦️.ts",ts)
json.loads((pathlib.Path(T)/(D+"🧪️tests/🔣️.json")).read_text(encoding='utf-8'))
patch="".join("".join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),"a/"+p,"b/"+p)) for p,(o,n) in edits.items())
pathlib.Path(sys.argv[1]).write_text(patch,encoding='utf-8')
