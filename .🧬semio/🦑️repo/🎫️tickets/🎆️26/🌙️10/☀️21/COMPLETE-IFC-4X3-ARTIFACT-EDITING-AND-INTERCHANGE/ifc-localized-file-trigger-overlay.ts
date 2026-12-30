/** 📂 Uses a localized visible label and preserves native file selection. */
export function applyLocalizedIfcFileTrigger(source: string): string {
  const selector = '      .file-input { flex-wrap: wrap; }\n      #file { width: 7.3rem; font-size: 0; }\n      #file::file-selector-button { font: 15px/1.45 system-ui, sans-serif; color: #102623; background: var(--accent); border: 0; border-radius: .3rem; padding: .42rem .65rem; cursor: pointer; }';
  const style = [
    "      .file-input { position: relative; }",
    "      #file { position: absolute; inset-inline-start: 0; inset-block-start: 50%; width: 1px; height: 1px; margin: 0; clip-path: inset(50%); }",
    "      #filelabel { min-height: 2.35rem; padding: .38rem .63rem; color: #102623; background: var(--accent); border: 1px solid transparent; border-radius: .35rem; cursor: pointer; }",
    "      #file:focus-visible + #filelabel { outline: 2px solid var(--focus); outline-offset: 3px; }",
    "      #file:disabled + #filelabel { color: #a4b0ba; background: var(--surface); border-color: var(--edge); cursor: default; }",
  ].join("\n");
  const input = '<input id="file" type="file" accept=".ifc,.ifczip,.zip,application/x-ifc,application/x-step,application/zip">';
  const old = '<label class="file-input"><span id="filelabel"></span> ' + input + '</label>';
  const updated = '<label class="file-input">' + input + '<span id="filelabel"></span></label>';
  const mobile = '        .file-input { flex-wrap: nowrap; }\n';
  for (const seam of [selector, old, mobile]) {
    if (source.split(seam).length !== 2) throw Error("Localized file trigger source anchor changed");
  }
  return source.replace(selector, style).replace(old, updated).replace(mobile, "");
}
