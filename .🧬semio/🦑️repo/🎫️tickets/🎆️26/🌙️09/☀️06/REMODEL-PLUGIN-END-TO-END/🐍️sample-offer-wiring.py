"""🎁️ Wires the sample offer into one tree (live or build) by exact anchors, keeping every other edit. Idempotent. Usage: sample-offer-wiring.py <tree root>"""
import os, sys

root = sys.argv[1]
OS = "🧰️framework/🛍️products/💻️os/🔨️modules"
EL = OS + "/📺️renderer/🧑‍🎨engine/🧱️elements"

def patch(path, marker, edits):
    target = os.path.join(root, path)
    source = open(target, encoding="utf8").read()
    if marker in source:
        return print("kept  ", path)
    for old, new in edits:
        if source.count(old) != 1:
            sys.exit(f"{path}: anchor found {source.count(old)} times: {old[:90]}")
        source = source.replace(old, new)
    open(target, "w", encoding="utf8").write(source)
    print("patched", path)

patch(EL + "/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", "offerSelectedFilesV1", [
    ("""  if (typeof document === "undefined") return Promise.resolve([]);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";""", """  const offered = offeredSelection;
  offeredSelection = null;
  if (offered !== null) return Promise.resolve(multiple ? offered : offered.slice(0, 1));
  if (typeof document === "undefined") return Promise.resolve([]);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";"""),
    ("""/** 📂️ Opens a picker without reading""", """let offeredSelection: readonly File[] | null = null;

/** 🎟️ Answers the next file selection with these files instead of a picker, so fetched files take the normal import path; returns the withdrawal. */
export function offerSelectedFilesV1(files: readonly File[]): () => void {
  offeredSelection = files;
  return () => {
    if (offeredSelection === files) offeredSelection = null;
  };
}

/** 📂️ Opens a picker without reading"""),
])

patch(EL + "/🏛️ShellHost/🪝️host-ports/🟦️.ts", "samples?:", [
    ("  formatCatalog?: PickedFileFormatCatalogPortV1;\n", "  formatCatalog?: PickedFileFormatCatalogPortV1;\n  samples?: import(\"../../🎁️sample-offer/🟦️.ts\").ShellSamplesPortV1;\n"),
])

patch(OS + "/🧑‍💻dev/🪝️host-ports/🟦️.ts", '"samples"', [
    ('Pick<ShellHostPortsV1, "formatCatalog">', 'Pick<ShellHostPortsV1, "formatCatalog" | "samples">'),
])

patch(OS + "/🧑‍💻dev/🟦️.ts", "options.samples", [
    ('readonly formatCatalog?: import("@semio-tech/framework-renderer-react").ShellHostPortsV1["formatCatalog"];',
     'readonly formatCatalog?: import("@semio-tech/framework-renderer-react").ShellHostPortsV1["formatCatalog"]; readonly samples?: import("@semio-tech/framework-renderer-react").ShellHostPortsV1["samples"];'),
    ("createFrameworkOsHostPortsV1(options.formatCatalog === undefined ? {} : { formatCatalog: options.formatCatalog })",
     "createFrameworkOsHostPortsV1({ ...(options.formatCatalog === undefined ? {} : { formatCatalog: options.formatCatalog }), ...(options.samples === undefined ? {} : { samples: options.samples }) })"),
])

patch(EL + "/🏛️ShellHost/🔶️core/🟦️.tsx", "historyStore", [
    ("pluginSupervisorById, syncProgramIdentity\n  } = core;", "pluginSupervisorById, syncProgramIdentity, historyStore\n  } = core;"),
    ("toolRunPanelNode, pluginSupervisorById, syncProgramIdentity };", "toolRunPanelNode, pluginSupervisorById, syncProgramIdentity, historyStore };"),
])

patch(EL + "/🏛️ShellHost/🟦️.tsx", "SampleOfferV1", [
    ('import { useCoreState } from "./🔶️core/🟦️.tsx";\n', 'import { useCoreState } from "./🔶️core/🟦️.tsx";\nimport { ShellSampleOfferV1 } from "./🎁️sample-hand-over/🟦️.tsx";\n'),
    ("pluginSupervisorById, syncProgramIdentity } = useCoreState({ props });", "pluginSupervisorById, syncProgramIdentity, historyStore } = useCoreState({ props });"),
    ("        <UIFind open={findOpen}", """        {props.hostPorts?.samples !== undefined && session && initialExampleReady && !error ? (
          <ShellSampleOfferV1 key={session.instanceId} port={props.hostPorts.samples} session={session} locale={uiLocale} controllerId={(focusedApp ?? session.app).controllerId} historyStore={historyStore} onAction={onAction} />
        ) : null}
        <UIFind open={findOpen}"""),
])
