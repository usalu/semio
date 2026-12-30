test("the full Semio catalog opens Tender Layout copies in Layout", async () => {
  const { S_FORMAT_CATALOG_V1 } = await import("../../../🚀️entry/🧭️format-catalog/🟦️.ts");
  const { routePickedFileV1 } = await import(pathToFileURL(shell).href);
  const route = name => routePickedFileV1(S_FORMAT_CATALOG_V1,{name,type:"application/json"},async()=>new Uint8Array());
  const layout = await route("Tender.LAYOUT.JSON");
  assert.equal(layout.kind,"routed");
  assert.equal(layout.artifactRef,"s.layout.layout@1/*");
  assert.equal((await route("Other.json")).artifactRef,"s.stdio.json@rfc8259/*");
});
