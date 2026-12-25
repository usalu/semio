exec(open("apply.py", encoding="utf-8").read())
H = E + "🏛️ShellHost/"
LC = H + "🗂️local-catalog/📂️files/🟦️.tsx"
edit(LC, 'untitled: { en: "Untitled {app}, {time}", de: "Unbenannt: {app}, {time}" },', 'untitled: { en: "Untitled", de: "Unbenannt" },')
edit(LC, """/** 🏷️ The readable name a document without one is kept under. */
export function untitledLocalFileNameV1(app: string, atMs: number, locale: string): string {
  return localizedLabelTextV1(labels.untitled, locale).replaceAll("{app}", app).replaceAll("{time}", new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(atMs));
}""", """/** 🏷️ The name a document without one is kept under: what its app declares for a new document (the `untitled` entry of its
 * terminology documents), else the neutral word, made unique among the kept ones by a number. */
export function untitledLocalFileNameV1(declared: string | undefined, documents: readonly Readonly<{ name: string }>[], locale: string): string {
  const base = declared || localizedLabelTextV1(labels.untitled, locale);
  const taken = new Set(documents.map((document) => document.name));
  let name = base;
  for (let index = 2; taken.has(name); index += 1) name = `${base} ${index}`;
  return name;
}""")
SC = H + "📤️document-transfer-tabs/🔶️scope/🟦️.tsx"
edit(SC, "untitledLocalFileNameV1(resolveManifestLabel(owner.session.app.label, uiTerminology, uiLocaleRef.current), Date.now(), uiLocaleRef.current)", "untitledLocalFileNameV1(declaredUntitledNameV1(owner.session.app), core.localCatalogRef.current.documents, uiLocaleRef.current)")
edit(SC, "  /** 🏷️ The name a retired program's document is kept under: its tab's own label, else a readable untitled one. */\n", """  /** 📛️ The name `app` declares for a new document, in the shell's language; `undefined` where it declares none. */
  const declaredUntitledNameV1 = (app: AppDefinition): string | undefined => {
    const label = app.terminologyBreadcrumbs?.untitled?.[0];
    return label === undefined ? undefined : resolveManifestLabel(label, uiTerminology, uiLocaleRef.current);
  };
  /** 🏷️ The name a retired program's document is kept under: its tab's own label, else a readable untitled one. */
""")
web(SC, "  const untitledDocumentName = (): string => freeDocumentNameV1(localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, uiLocaleRef.current), core.localCatalogRef.current.documents);", "  const untitledDocumentName = (app: AppDefinition): string => untitledLocalFileNameV1(declaredUntitledNameV1(app), core.localCatalogRef.current.documents, uiLocaleRef.current);")
t = open(f"{R}/{SC}", encoding="utf-8").read()
t = t.replace("const name = untitledDocumentName();", "const name = untitledDocumentName(target.app);")
open(f"{R}/{SC}", "w", encoding="utf-8").write(t)
TR = H + "📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx"
web(TR, "core.localDataDir && offersNewDocumentV1(focusedApp) ? localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, uiLocale) : null;", "core.localDataDir && focusedApp && offersNewDocumentV1(focusedApp) ? focusedApp.terminologyBreadcrumbs?.untitled?.[0] === undefined ? localizedLabelTextV1(NEW_DOCUMENT_COMMAND_V1.untitled, uiLocale) : resolveManifestLabel(focusedApp.terminologyBreadcrumbs.untitled[0]!, uiTerminology, uiLocale) : null;")
CD = H + "🗄️shell-uri-documents/🟠️close-document/🟦️.ts"
edit(CD, "name: () => untitledLocalFileNameV1(app === undefined ? appId : resolveManifestLabel(app.label, core.uiTerminologyRef.current, core.uiLocaleRef.current), Date.now(), core.uiLocaleRef.current),", "name: () => untitledLocalFileNameV1(app?.terminologyBreadcrumbs?.untitled?.[0] === undefined ? undefined : resolveManifestLabel(app.terminologyBreadcrumbs.untitled[0]!, core.uiTerminologyRef.current, core.uiLocaleRef.current), core.localCatalogRef.current.documents, core.uiLocaleRef.current),")
FW = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/"
edit(FW + "🏗️try-build-definition/🦀️.rs", 'if !(terminology_id == "native" || self.terminologies.iter().any(|id| id == terminology_id)) {', 'if !(terminology_id == "native" || terminology_id == "untitled" || self.terminologies.iter().any(|id| id == terminology_id)) {')
edit(FW + "🧱️builder-identity-and-modes/🦀️.rs", """    /// `id` must also be declared via `terminology` — validated in `build_definition`.
    pub async fn terminology_document(""", """    /// `id` must also be declared via `terminology` — validated in `build_definition`. Two ids are reserved and need no
    /// declaration: `native`, and `untitled`, whose one segment is the name a new document of the app starts with.
    pub async fn terminology_document(""")
B = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/"
for subset in ["🧱️base", "🔒️strict", "🌉️transitional"]:
    rel = B + subset + "/✏️editor/🦀️.rs"
    text = open(f"{N}/{rel}", encoding="utf-8").read()
    at = text.index('.terminology_document("native"')
    end = text.index("\n", at)
    line = text[at:end]
    edit(rel, line, line + '.terminology_document("untitled", [semio_plugin::LocalizedLabel::native("Untitled spreadsheet", "Unbenannte Tabelle")])')
    print(line[-120:])
