/** 🎮️ Project the PDF playground from the staged descriptor that actually owns the selected app. */
export function projectPdfPlayground(catalog, descriptor, authority, variant) {
  if (!descriptor || descriptor.descriptorVersion !== 1 || descriptor.role !== "plugin" ||
      descriptor.packageId !== authority.componentPackageId || descriptor.manifest?.pluginId !== authority.pluginId ||
      !Array.isArray(descriptor.manifest?.apps)) throw Error("Exact staged PDF descriptor identity required");
  const rows = catalog.playgrounds.filter(row => row.variant === variant);
  if (rows.length !== 1 || rows[0].pluginId !== authority.pluginId || typeof rows[0].app !== "string") throw Error("Exact PDF playground identity required");
  const row = rows[0];
  if (!Array.isArray(authority.variants) || !authority.variants.includes(variant) || !Array.isArray(authority.apps) || authority.apps.length !== 1 || row.app !== authority.apps[0]) throw Error("Captured PDF app identity required");
  const matches = descriptor.manifest.apps.filter(app => app?.id === row.app);
  if (matches.length !== 1 || matches[0].role !== "editor") throw Error("Selected PDF editor must be declared exactly once");
  const editor = matches[0], dialect = editor.dialect;
  const parsed = /^([^@]+)@([^/]+)\/([^#]+)#editor$/u.exec(row.app);
  if (!parsed || !dialect || dialect.artifactKind !== parsed[1] || dialect.standard !== parsed[2] || dialect.subset !== parsed[3]) throw Error("Selected PDF editor dialect mismatch");
  const viewerId = row.app.slice(0, -"#editor".length) + "#viewer";
  const viewers = descriptor.manifest.apps.filter(app => app?.id === viewerId);
  if (viewers.length > 1 || viewers.some(app => app.role !== "viewer" || !app.dialect || ["artifactKind", "standard", "subset"].some(key => app.dialect[key] !== dialect[key]))) throw Error("Contradictory PDF viewer descriptor");
  const projected = { ...row };
  if (!viewers.length) delete projected.viewerPath;
  return { ...catalog, playgrounds: catalog.playgrounds.map(current => current === row ? projected : current) };
}
