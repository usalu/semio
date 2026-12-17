export async function verifyLoadOwner(ctx, row: RegExp, caseName: string, expectedId: string): Promise<string> {
  if (!await ctx.toSummary()) throw Error("Could not clear the previous load selection");
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Load Cases");
  await ctx.openCases();
  const candidates = ctx.artTree().getByText(row);
  const suffix = Buffer.byteLength(expectedId, "utf8") + ":" + expectedId;
  let observed: string[] = [];
  const found = await ctx.until(async () => {
    const owners = await candidates.evaluateAll(elements => {
      const seen = new Set<Element>();
      return elements.flatMap((element, index) => {
        const owner = element.closest('[role="treeitem"]') ?? element;
        if (seen.has(owner)) return [];
        seen.add(owner);
        return [{ id: owner.id, index }];
      });
    });
    observed = owners.map(({ id }) => id);
    const matches = owners.filter(({ id }) => id.endsWith(suffix));
    if (matches.length > 1) throw Error("Duplicate persisted load identity " + expectedId);
    if (matches.length === 0) return false;
    await candidates.nth(matches[0].index).click({ timeout: 8000 });
    return (await ctx.selection()).id === expectedId;
  }, 45_000, 120);
  if (found < 0) throw Error("Could not select persisted load " + expectedId + " from " + JSON.stringify(observed));
  const read = await ctx.until(async () => {
    const owner = await ctx.field("Load Case", ["load.case"]);
    return owner && (await ctx.readField(owner)).trim() === caseName;
  }, 12_000, 120);
  if (read < 0) throw Error("The authored load inspector does not show " + caseName);
  return expectedId;
}
