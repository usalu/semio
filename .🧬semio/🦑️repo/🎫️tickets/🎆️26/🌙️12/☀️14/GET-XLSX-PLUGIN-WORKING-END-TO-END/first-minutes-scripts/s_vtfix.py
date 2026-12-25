exec(open("apply.py", encoding="utf-8").read())
T = I + "🧪️tests/🧰️first-minutes/🟦️.tsx"
edit(T, 'expect(screen.getByLabelText("Title")).toBe(region.querySelector("input"));', 'expect(screen.getByRole("textbox", { name: "Title" })).toBe(region.querySelector("input"));')
edit(T, "const state = (mode: string) => ({ active: true, mode, seed: null, touch: false, edit: () => {}, surface: \"cell\", focus: false, shown: \"3\" });", "const state = (mode: string) => ({ active: true, mode, seed: null, touch: false, edit: () => {}, surface: \"cell\", focus: true, shown: \"3\" });")
