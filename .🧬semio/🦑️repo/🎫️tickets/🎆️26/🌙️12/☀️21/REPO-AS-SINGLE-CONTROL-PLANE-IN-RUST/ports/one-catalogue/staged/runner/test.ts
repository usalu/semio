
test("a runner refuses an unpublished command", () => {
  for (const item of JSON.parse(readFileSync(new URL("../🧫️fixtures/🔣️runner.json", import.meta.url), "utf8")) as {words: string[]; refused: string | null}[]) {
    expect(refusedInsideRunner(item.words, "/work"), item.words.join(" ")).toBe(item.refused);
  }
});
