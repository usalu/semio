import errno
import json
import subprocess
import sys
from zipfile import ZIP_DEFLATED, ZipFile
from xml.sax.saxutils import escape
from pathlib import Path
from tempfile import TemporaryDirectory


SITE = """<!doctype html>
<html lang="en"><head><title>Smoke harness fixture</title><link rel="icon" href="data:,"></head>
<body>
<main data-shell-id="architect" data-shell-ready="true">
  <button id="ui.mobilePanel.toggle" aria-label="Panel" aria-pressed="false" hidden>Panel</button>
  <section id="storage-status" data-semio-browser-documents="fresh">
    <span id="storage-message" role="status"></span>
    <button data-semio-browser-document-action="list" type="button">Documents</button>
    <button data-semio-browser-document-action="new" type="button">New document</button>
    <ul id="stored-documents" hidden><li data-semio-browser-document="fixture-saved" hidden><button data-semio-browser-document-action="open" type="button">Open</button></li><li data-semio-browser-document="fixture-new" hidden><button data-semio-browser-document-action="open" type="button">Open</button></li></ul>
  </section>
  <button id="playground.navbar.fixture" role="combobox" type="button">Example</button><div id="example-options" role="listbox" hidden><button id="blank-example" role="option" type="button"></button></div>
  <div data-slot="layout-canvas-bleed">
  <button id="adjacency" type="button"></button>
  <div id="spaces" role="grid">
    <div role="row">
      <div id="cell" role="gridcell" aria-selected="false">
        <input aria-label="Name" value="Reception">
      </div>
    </div>
  </div>
  <button type="button" data-tab-id="architect-search">Search</button>
  <button type="button" data-tab-id="architect-checks">Checks</button>
  <button type="button" data-tab-id="framework.panel.catalogue">Catalogue</button>
  <section data-surface-window-kind-id="architect-graph">
    <div role="application" aria-label="Graph">
      <canvas></canvas>
      <ul><li data-graph-outline-node="space"><button id="graph-space" aria-pressed="false"></button></li></ul>
    </div>
  </section>
  <section data-surface-window-kind-id="architect-report">
    <div role="tree">
      <div id="report-generate" role="treeitem" aria-expanded="false"></div>
      <div id="report-command" role="treeitem" hidden></div>
      <div id="architect-report.saved.fixture" role="treeitem" aria-selected="false" hidden>Saved fixture report</div>
      <div id="report-kind" role="treeitem" hidden></div>
      <div id="report-sections" role="treeitem" hidden></div>
      <div id="report-overview" role="treeitem" hidden></div>
      <div id="report-space-count" role="treeitem" hidden></div>
    </div>
  </section>
  </div>
  <div data-slot="panel" data-panel="mobilePanel" hidden><div data-slot="mobile-panel-content"></div></div>
  <aside data-slot="panel" data-anchor="top-left">
    <section id="search-panel" hidden>
      <input id="query">
      <div id="result-heading"></div><div id="result-name"></div>
    </section>
    <section id="catalogue-panel" hidden>
      <button type="button" id="add-space"></button>
      <button type="button" id="export-csv"></button>
      <button type="button" id="export-xlsx"></button>
      <button type="button" id="import-csv"></button>
      <input type="file" id="import-picker" accept=".csv" hidden>
    </section>
  </aside>
  <aside data-slot="panel" data-anchor="top-right">
    <section id="checks-panel" hidden>
      <button type="button" id="validate"></button>
      <div id="validation-result"></div>
      <button type="button" id="analyse-gap"></button>
      <div id="analysis-result" hidden></div>
    </section>
  </aside>
</main>
<script src="/r/0123456789ab/semio-boot.js"></script>
<script>
const de = navigator.language.startsWith("de");
const adjacency = document.querySelector("#adjacency");
const spaces = document.querySelector("#spaces");
const cell = document.querySelector("#cell");
const name = cell.querySelector("input");
const graphSpace = document.querySelector("#graph-space");
const kept = JSON.parse(localStorage.getItem("architect-fixture") ?? "null");
const keptNew = JSON.parse(localStorage.getItem("architect-fixture-new") ?? "null");
const newIdentityFault = false;
const blankExampleFault = false;
let active = sessionStorage.getItem("architect-active") ?? "saved";
const stored = active === "fresh" ? null : active === "new" ? keptNew : kept;
let hasOriginal = kept !== null, hasNew = keptNew !== null;
const statusNode = document.querySelector("#storage-status");
const storedList = document.querySelector("#stored-documents");
const originalRow = storedList.querySelector('[data-semio-browser-document="fixture-saved"]');
const newRow = storedList.querySelector('[data-semio-browser-document="fixture-new"]');
let space = stored?.space ?? name.value;
let changed = stored?.changed ?? false;
name.value = space;
function updateRows() {
  for (const [row, present, identity] of [[originalRow, hasOriginal, "saved"], [newRow, hasNew, "new"]]) {
    row.hidden = !present;
    if (present && active === identity) row.setAttribute("aria-current", "true");
    else row.removeAttribute("aria-current");
    row.querySelector("button").disabled = present && active === identity;
  }
}
function showSaved() {
  statusNode.dataset.semioBrowserDocuments = "saved";
  document.querySelector("#storage-message").textContent = de ? "In diesem Browser gespeichert." : "Saved in this browser.";
  updateRows();
}
if (stored) showSaved(); else updateRows();
statusNode.querySelector('[data-semio-browser-document-action="list"]').onclick = () => { storedList.hidden = !storedList.hidden; };
statusNode.querySelector('[data-semio-browser-document-action="new"]').onclick = () => { sessionStorage.setItem("architect-active", "fresh"); location.reload(); };
originalRow.querySelector("button").onclick = () => { sessionStorage.setItem("architect-active", "saved"); location.reload(); };
newRow.querySelector("button").onclick = () => { sessionStorage.setItem("architect-active", "new"); location.reload(); };
function save() {
  if (active === "fresh") active = newIdentityFault ? "saved" : "new";
  localStorage.setItem(active === "new" ? "architect-fixture-new" : "architect-fixture", JSON.stringify({ space, changed }));
  if (active === "new") hasNew = true; else hasOriginal = true;
  sessionStorage.setItem("architect-active", active);
  showSaved();
}
function updateNameLabel() {
  name.setAttribute("aria-label", `Name · ${de ? "Raum" : "Space"} 2 · ${space}`);
}
updateNameLabel();
function update() {
  const kind = changed ? (de ? "Bevorzugt" : "Preferred") : (de ? "Erforderlich" : "Required");
  adjacency.textContent = `${space} ↔ Waiting [${kind}]`;
  graphSpace.textContent = `${space}, ${de ? "Knoten" : "node"}`;
}
document.documentElement.lang = de ? "de" : "en";
spaces.setAttribute("aria-label", de ? "Räume" : "Spaces");
adjacency.addEventListener("click", () => { changed = true; update(); save(); });
name.addEventListener("mousedown", () => {
  cell.setAttribute("aria-selected", "true");
  graphSpace.setAttribute("aria-pressed", "true");
});
name.addEventListener("blur", () => { space = name.value; updateNameLabel(); update(); save(); });
const show = id => { document.querySelector(id).hidden = false; };
const hide = id => { document.querySelector(id).hidden = true; };
document.querySelector('[data-tab-id="architect-search"]').onclick = () => { hide("#catalogue-panel"); show("#search-panel"); };
document.querySelector('[data-tab-id="architect-checks"]').onclick = () => show("#checks-panel");
document.querySelector('[data-tab-id="framework.panel.catalogue"]').onclick = () => { hide("#search-panel"); show("#catalogue-panel"); };
const examplePicker = document.getElementById("playground.navbar.fixture");
const exampleOptions = document.querySelector("#example-options");
const blankExample = document.querySelector("#blank-example");
blankExample.textContent = de ? "Leeres Raumprogramm" : "Blank program";
examplePicker.onclick = () => { exampleOptions.hidden = false; };
blankExample.onclick = () => {
  exampleOptions.hidden = true;
  examplePicker.textContent = blankExample.textContent;
  if (!blankExampleFault) name.remove();
};
const addSpace = document.querySelector("#add-space");
addSpace.textContent = de ? "Raum hinzufügen" : "Add space";
const graphGrowthFault = false;
addSpace.onclick = () => {
  if (name.isConnected) {
    if (graphGrowthFault) throw new Error("fixture graph update fault");
    const node = document.createElement("li");
    node.dataset.graphOutlineNode = "extra";
    document.querySelector("#graph-space").closest("ul").append(node);
    const graphCanvas = document.querySelector("canvas");
    graphCanvas.removeAttribute("data-graph-presentation");
    requestAnimationFrame(() => graphCanvas.setAttribute("data-graph-presentation", "presented"));
    return;
  }
  document.querySelector("#cell").append(name);
  space = "New space";
  name.value = space;
  updateNameLabel();
  update();
  save();
};
const query = document.querySelector("#query");
query.setAttribute("aria-label", de ? "Suche (Eingabetaste drücken)" : "Search (press Enter)");
query.onblur = () => {
  document.querySelector("#result-heading").textContent = de ? "Ergebnisse" : "Results";
  document.querySelector("#result-name").textContent = query.value === space ? space : "";
};
const action = document.querySelector("#validate");
const status = document.querySelector("#validation-result");
action.textContent = de ? "Prüfung starten" : "Run validation";
status.textContent = de ? "Starten Sie die Prüfung des Raumprogramms." : "Run validation to check the program.";
action.onclick = () => {
  status.textContent = de ? "Die letzte Prüfung hat keine Probleme gefunden." : "Findings in the last run: 2";
};
const analyseGap = document.querySelector("#analyse-gap");
const analysisResult = document.querySelector("#analysis-result");
analyseGap.textContent = de ? "Lücke" : "Gap";
analysisResult.textContent = de ? "Lückenanalyse" : "Gap Analysis";
analyseGap.onclick = () => { analysisResult.hidden = false; };
const graphPresentationFault = false;
if (!graphPresentationFault) document.querySelector("canvas").setAttribute("data-graph-presentation", "presented");
const mobileToggleFault = false;
if (window.matchMedia("(max-width: 639px)").matches) {
  const toggle = document.getElementById("ui.mobilePanel.toggle");
  const panel = document.querySelector('[data-panel="mobilePanel"]');
  const content = panel.querySelector('[data-slot="mobile-panel-content"]');
  panel.insertBefore(document.querySelector('[data-tab-id="architect-checks"]'), content);
  content.append(document.querySelector("#checks-panel"));
  document.querySelectorAll('aside[data-slot="panel"]').forEach(node => { node.hidden = true; });
  const floor = document.querySelector('[data-slot="layout-canvas-bleed"]');
  toggle.hidden = false;
  toggle.onclick = () => {
    if (mobileToggleFault) return;
    const open = toggle.getAttribute("aria-pressed") !== "true";
    toggle.setAttribute("aria-pressed", String(open));
    panel.hidden = !open;
    floor.inert = open;
  };
}
const generateReport = document.querySelector("#report-generate");
const reportCommand = document.querySelector("#report-command");
const reportKind = document.querySelector("#report-kind");
const reportSections = document.querySelector("#report-sections");
const savedReport = document.getElementById("architect-report.saved.fixture");
generateReport.textContent = de ? "Bericht erstellen" : "Generate report";
reportCommand.textContent = de ? "Kurzfassung" : "Executive Summary";
reportKind.textContent = de ? "Art: Zusammenfassung" : "Type: Executive summary";
reportSections.textContent = de ? "Abschnitte" : "Sections";
document.querySelector("#report-overview").textContent = de ? "Übersicht" : "Overview";
document.querySelector("#report-space-count").textContent = de ? "2 Räume" : "2 elements";
generateReport.onclick = () => {
  generateReport.setAttribute("aria-expanded", "true");
  reportCommand.hidden = false;
};
reportCommand.onclick = () => {
  savedReport.hidden = false;
  savedReport.setAttribute("aria-selected", "true");
  reportKind.hidden = false;
  reportSections.hidden = false;
  show("#report-overview");
  show("#report-space-count");
};
const exportCsv = document.querySelector("#export-csv");
exportCsv.textContent = de ? "Register als CSV exportieren" : "Export registers as CSV";
exportCsv.onclick = () => {
  const link = document.createElement("a");
  link.download = "fixture.registers.csv";
  link.href = URL.createObjectURL(new Blob([`register,id,name\nelements,fixture-space,${space}\n`], { type: "text/csv" }));
  link.click();
  URL.revokeObjectURL(link.href);
};
const exportXlsx = document.querySelector("#export-xlsx");
exportXlsx.textContent = de ? "Raumprogramm als Excel exportieren" : "Export program as Excel";
exportXlsx.onclick = () => {
  const link = document.createElement("a");
  link.download = "fixture.xlsx";
  link.href = de ? "/de.xlsx" : "/en.xlsx";
  link.click();
};
const importButton = document.querySelector("#import-csv");
const importPicker = document.querySelector("#import-picker");
importButton.textContent = de ? "Raumprogrammdatei importieren" : "Import program file";
importButton.onclick = () => importPicker.click();
importPicker.onchange = async () => {
  const csv = await importPicker.files[0].text();
  const match = csv.match(/^register,id,name\\nelements,fixture-space,"([^"]+)"$/);
  if (!match) return;
  space = match[1];
  name.value = space;
  updateNameLabel();
  update();
  save();
};
update();
</script>
</body>
</html>
"""

def write_workbook(path: Path, name: str, shared: bool) -> None:
    main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
    relationships = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
    package = "http://schemas.openxmlformats.org/package/2006/relationships"
    workbook = f'<workbook xmlns="{main}" xmlns:r="{relationships}"><sheets><sheet name="elements" sheetId="1" r:id="rId1"/></sheets></workbook>'
    rels = f'<Relationships xmlns="{package}"><Relationship Id="rId1" Type="{relationships}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>'
    value = '<c r="B2" t="s"><v>0</v></c>' if shared else f'<c r="B2" t="inlineStr"><is><t>{escape(name)}</t></is></c>'
    sheet = f'<worksheet xmlns="{main}"><sheetData><row r="1"><c r="B1" t="inlineStr"><is><t>name</t></is></c></row><row r="2">{value}</row></sheetData></worksheet>'
    with ZipFile(path, "w", compression=ZIP_DEFLATED) as archive:
        archive.writestr("xl/workbook.xml", workbook)
        archive.writestr("xl/_rels/workbook.xml.rels", rels)
        archive.writestr("xl/worksheets/sheet1.xml", sheet)
        if shared:
            archive.writestr("xl/sharedStrings.xml", f'<sst xmlns="{main}"><si><t>{escape(name)}</t></si></sst>')


ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with TemporaryDirectory(prefix="s-", dir=generated) as scratch:
        pages = Path(scratch)
        arguments = [argument for argument in sys.argv[1:] if argument != "--proof"]
        proof = "--proof" in sys.argv
        verifier = "verify-programming-proof.ts" if proof else "verify-pages.ts"
        broken_boot = arguments == ["--test-boot-failure"]
        raw_site = arguments == ["--test-unpacked-site"]
        mobile_failure = arguments == ["--test-mobile-failure"]
        real_pack = arguments == ["--test-real-pack"]
        managed_rejection = arguments == ["--test-managed-refusal"]
        managed_lost_reload = arguments == ["--test-managed-lost-reload"]
        managed_mobile_failure = arguments == ["--test-managed-mobile-failure"]
        managed_identity_failure = arguments == ["--test-managed-new-reuses-original"]
        managed_blank_failure = arguments == ["--test-managed-blank-retains-space"]
        managed_presentation_failure = arguments == ["--test-managed-unpresented-graph"]
        managed_graph_growth_failure = arguments == ["--test-managed-graph-growth"]
        managed_install = arguments == ["--test-managed-install"] or managed_rejection or managed_lost_reload or managed_mobile_failure or managed_identity_failure or managed_blank_failure or managed_presentation_failure or managed_graph_growth_failure
        if real_pack or managed_install:
            distribution = pages / "d"
            assets = distribution / "assets"
            assets.mkdir(parents=True)
            head, script = SITE.split('<script src="/r/0123456789ab/semio-boot.js"></script>', 1)
            html = head + '<script type="module" src="/assets/fixture.js"></script></body></html>'
            body = script.split("<script>", 1)[1].split("</script>", 1)[0].replace('de ? "/de.xlsx" : "/en.xlsx"', 'new URL(de ? "../de.xlsx" : "../en.xlsx", import.meta.url).href')
            if managed_rejection:
                body = 'throw new Error("managed fixture refused");\n' + body
            if managed_lost_reload:
                body = body.replace('localStorage.getItem("architect-fixture")', 'null')
            if managed_graph_growth_failure:
                body = body.replace("const graphGrowthFault = false;", "const graphGrowthFault = true;", 1)
            if managed_presentation_failure:
                body = body.replace("const graphPresentationFault = false;", "const graphPresentationFault = true;", 1)
            if managed_blank_failure:
                body = body.replace("const blankExampleFault = false;", "const blankExampleFault = true;", 1)
            if managed_identity_failure:
                body = body.replace("const newIdentityFault = false;", "const newIdentityFault = true;", 1)
            if managed_mobile_failure:
                body = body.replace("const mobileToggleFault = false;", "const mobileToggleFault = true;", 1)
            (distribution / "index.html").write_text(html, encoding="utf-8")
            (assets / "fixture.js").write_text(body, encoding="utf-8")
            write_workbook(distribution / "en.xlsx", "Reception desk", shared=False)
            write_workbook(distribution / "de.xlsx", "Empfangstheke", shared=True)
            if managed_install:
                install = next(Path("🧰️framework").glob("**/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts"))
                definition = next(Path("🧰️framework").glob("**/🌐️static-site/🎛️sites/🔣️.json"))
                site = json.loads(definition.read_text(encoding="utf-8"))["programming"]
                for required in site["requiredFiles"][1:]:
                    path = distribution / (required[0] if isinstance(required, list) else required)
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(b"synthetic fixture")
                checkout = pages / "t"
                (checkout / ".git").mkdir(parents=True)
                head = "ref: refs/heads/main\n"
                (checkout / ".git" / "HEAD").write_text(head, encoding="utf-8")
                (checkout / "CNAME").write_text(site["host"] + "\n", encoding="utf-8")
                verifier = (ticket / verifier).resolve().relative_to(Path.cwd())
                install_command = ["repo", str(install), "static-site", "programming", str(distribution), str(checkout), "--verify-with", str(verifier)]
                if managed_rejection or managed_lost_reload or managed_mobile_failure or managed_identity_failure or managed_blank_failure or managed_presentation_failure or managed_graph_growth_failure:
                    before = {path.relative_to(checkout): path.read_bytes() for path in checkout.rglob("*") if path.is_file()}
                    rejected = subprocess.run(install_command, capture_output=True, text=True, timeout=90)
                    diagnostic = rejected.stdout + rejected.stderr
                    expected = "fixture graph update fault" if managed_graph_growth_failure else "Architect smoke failed before ready" if managed_presentation_failure else "Architect smoke failed after new" if managed_blank_failure else "New document reused the previous saved identity" if managed_identity_failure else "mobile-panel-did-not-open" if managed_mobile_failure else "Architect smoke failed after save" if managed_lost_reload else "managed fixture refused"
                    assert rejected.returncode and expected in diagnostic, diagnostic
                    assert before == {path.relative_to(checkout): path.read_bytes() for path in checkout.rglob("*") if path.is_file()}
                    print(f"Managed CLI verified its refusal ({expected}) and preserved every checkout file.")
                    sys.exit(0)
                subprocess.run(install_command, check=True)
                assert (checkout / ".git" / "HEAD").read_text(encoding="utf-8") == head
                subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "run", str(verifier), str(checkout)], check=True)
                print("Managed CLI fixture passed Chromium before and after the Pages installation.")
            else:
                subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "run", str(ticket / "verify-packed-fixture.ts"), str(pages)], check=True)
            sys.exit(0)
        body = SITE.replace('<script>', '<script>throw new Error("fixture boot did not initialize");', 1) if broken_boot else SITE
        if mobile_failure:
            body = body.replace("const mobileToggleFault = false;", "const mobileToggleFault = true;", 1)
        (pages / "index.html").write_text(body, encoding="utf-8")
        if not raw_site:
            (pages / "semio-site.json").write_text(json.dumps({"release": "0123456789ab"}), encoding="utf-8")
            boot = pages / "r" / "0123456789ab" / "semio-boot.js"
            boot.parent.mkdir(parents=True)
            boot.write_text("", encoding="utf-8")
        write_workbook(pages / "en.xlsx", "Reception desk", shared=False)
        write_workbook(pages / "de.xlsx", "Empfangstheke", shared=True)
        command = ["repo", "tools", "exec", "--light", "bun", "--", "run", str(ticket / verifier), str(pages)]
        if broken_boot:
            failed = subprocess.run(command, capture_output=True, text=True, timeout=20)
            diagnostic = failed.stdout + failed.stderr
            if (
                failed.returncode == 0
                or "Architect smoke failed before ready" not in diagnostic
                or "fixture boot did not initialize" not in diagnostic
            ):
                raise AssertionError(diagnostic)
            print("The browser gate reported the boot fault before entering the readiness wait.")
        elif mobile_failure:
            failed = subprocess.run(command, capture_output=True, text=True, timeout=60)
            diagnostic = failed.stdout + failed.stderr
            if failed.returncode == 0 or "mobile-panel-did-not-open" not in diagnostic:
                raise AssertionError(diagnostic)
            print("The browser gate rejected the broken mobile panel toggle.")
        elif raw_site:
            failed = subprocess.run(command, capture_output=True, text=True, timeout=20)
            diagnostic = failed.stdout + failed.stderr
            if failed.returncode == 0 or "has no packed release manifest" not in diagnostic:
                raise AssertionError(diagnostic)
            print("The browser gate refused a raw distribution before opening Chromium.")
        else:
            subprocess.run(command, check=True)
finally:
    try:
        generated.rmdir()
    except FileNotFoundError:
        pass
    except OSError as error:
        if error.errno not in (errno.ENOTEMPTY, errno.EEXIST):
            raise
