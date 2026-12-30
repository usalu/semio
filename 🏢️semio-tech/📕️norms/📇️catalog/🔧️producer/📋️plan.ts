type ComponentDeclaration = Readonly<{ name: string; manifest: string }>;

/** 🧾️ Requires one build member per catalog-owned component and its exact manifest. */
export function requireNormsReleasePlanV1(owners: readonly ComponentDeclaration[], members: readonly ComponentDeclaration[]): void {
  const key = ({ name, manifest }: ComponentDeclaration) => JSON.stringify([manifest, name]);
  const expected = new Set(owners.map(key)), planned = new Set(members.map(key));
  if (!owners.length || expected.size !== owners.length || planned.size !== members.length || expected.size !== planned.size || [...expected].some(member => !planned.has(member))) {
    throw Error("The release plan must contain exactly the declared Norms components");
  }
}
