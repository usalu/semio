r = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🗺️grid-view/🟦️.tsx"
edit(r, """      mount({ bounds });
      expect(screen.getByRole<HTMLButtonElement>("button", { name: "Merge cells" }).disabled).toBe(true);""", """      mount({ bounds });
      fireEvent.mouseDown(cellOf("rId1!B1"), { button: 0 });
      expect(screen.getByRole<HTMLButtonElement>("button", { name: "Merge cells" }).disabled).toBe(true);""")
edit(r, """      expect(screen.getByRole<HTMLButtonElement>("button", { name: "Merge cells" }).disabled).toBe(true);
      fireEvent.mouseDown(cellOf("rId1!B1"), { button: 0 });
""", """      expect(screen.getByRole<HTMLButtonElement>("button", { name: "Merge cells" }).disabled).toBe(true);
""")
