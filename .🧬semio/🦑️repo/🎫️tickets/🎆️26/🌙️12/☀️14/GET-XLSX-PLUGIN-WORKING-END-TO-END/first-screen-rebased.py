"""🔤️ Rebased tree only: the glyph codes of the toolbar use the compact option names live brought, which the stage does not hold."""
U = "🧰️framework/🔨️modules/🖱️ui/"
r = U + "🧱️elements/🎮️Engagement/🟦️.tsx"
edit(r, """  const pair = /^.+\\(([A-Z]{2,3})\\)$/.exec(icon.text);""", """  const pair = /^.+\\(([A-Z]{1,3}|[A-Z]→[A-Z]|\\.0[+−]|\\p{S})\\)$/u.exec(icon.text);""")
r = U + "🧱️elements/🎮️Engagement/🧪️tests/🧩️component/🟦️.tsx"
edit(r, """  it("leaves a typed value""", """  it("shows a single letter or symbol code of a command and keeps its name", () => {
    for (const [full, short] of [["Bold (B)", "B"], ["Fett (F)", "F"], ["Align left (⇤)", "⇤"], ["Sort ascending (A→Z)", "A→Z"], ["More decimals (.0+)", ".0+"]]) {
      expect(compactControlText(written(full!))).toEqual({ icon: written(short!), name: full });
    }
    for (const kept of ["Height (m)", "Radius (mm)", "Item (2)"]) expect(compactControlText(written(kept))).toEqual({ icon: written(kept) });
  });

  it("leaves a typed value""")

