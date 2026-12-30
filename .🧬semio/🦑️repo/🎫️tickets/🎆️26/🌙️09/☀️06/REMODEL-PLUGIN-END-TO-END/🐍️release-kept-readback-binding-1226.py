"""🔒️ Replays the live provisional attachment guard on the pinned browser diagnostic."""

import argparse
import hashlib
from pathlib import Path


HOST = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost")
HELPER = Path("📥️kept-readback/🟦️.ts")
EVENTS = Path("🧵️backbone-worker/📬️document-event-messages/🟦️.ts")
BINDER = Path("🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts")
ADMISSION = BINDER.parent / "🧷️port-admission/🟦️.ts"
BASELINES = {
    BINDER: "0552e8f092fe30d8ff5a5b996b69af69ca07c0ff7f261bda62730468ba8b4602",
    EVENTS: "deac9e259b340c456ee7c841a384fd01f5c1e080ff4aba925c637c749be8e01f",
    HELPER: "86ec3fce10a47c5cfda10675b7aa33c6fbe2fb71130eca65e1debb0fad1059cd",
}
REVISED = {
    BINDER: "465a7f11c4eb22f6d125e3055a202ed5c3f45ca403ba014f3d93fa6a2a099ab5",
    EVENTS: "4f9a12eff421d040e957ada1ab24c52375918060b6e0c982acac57a759c98723",
    HELPER: "6e4827b684eacc237f4834440be99de73708c812fd1614ff92da731ed1a00780",
    ADMISSION: "5b29d644cd80e908f95a5b9e543b09ed661aa8b79e3375c11fb330b3e708097d",
}


def digest(text):
    return hashlib.sha256(text).hexdigest()


def once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"pinned binding anchor changed: {old.strip()[:100]}")
    return text.replace(old, new, 1)


def block(source, left, right):
    start = source.index(left)
    return source[start:source.index(right, start)]


def revise_binder(live, old):
    begin, task, pair = "  const bindDocumentBackbone = useCallback(", "  type DocumentArchiveLoadTaskV1 =", "  const loadDocumentPair = useCallback("
    old_bind, live_bind = (block(source, begin, task) for source in (old, live))
    send, merge = "      send: message => {", "      merge: (conflicts, report)"
    live_bind = once(live_bind, block(live_bind, send, merge), block(old_bind, send, merge))
    header = next(line.lstrip().removeprefix("export ") for line in live.splitlines() if "type DocumentPortAdmissionV1 =" in line)
    old = once(old, old_bind, "  " + header + "\n" + live_bind)
    old = once(old, block(old, task, pair), block(live, task, pair))
    import_admission = next(line for line in live.splitlines() if line.startswith("import {") and "createDocumentPortLeaseV1" in line)
    old = import_admission + "\n" + old
    previous = '''      load: (value: DocumentArchivePack, load?: NonNullable<PluginWasmHandle["loadAppDocumentArchive"]>) => loadDocumentArchive(plugin, program.instanceId, value, current, { signal, load, progress: showLoad }).finally(() => showLoad(null)),'''
    revised = '''      load: (value: DocumentArchivePack, load?: NonNullable<PluginWasmHandle["loadAppDocumentArchive"]>, onPort?: (admission: Readonly<{ commit(): boolean; retire(): Promise<void> }>) => void) =>
        loadDocumentArchive(plugin, program.instanceId, value, current, { signal, load, onPort, progress: showLoad }).finally(() => showLoad(null)),'''
    return once(old, previous, revised)


def revise_events(live, old):
    guard_start, ports_start = "        let reuseCancelled = false", "        const ports = documentArchivePorts("
    old = once(old, block(old, guard_start, ports_start), block(live, guard_start, ports_start))
    old = once(old, "entry.session, () => held() && !reuseCancelled, entry.cancel?.signal", "entry.session, replacementCurrent, entry.cancel?.signal")
    old = once(old, "choose?: (native: () => Promise<void>) => Promise<void>): Promise<boolean>", "choose?: (native: () => Promise<void>) => Promise<void>, onPort?: (admission: Readonly<{ commit(): boolean; retire(): Promise<void> }>) => void): Promise<boolean>")
    old = once(old, "return ports.load(value, selecting(plugin.loadAppDocumentArchive));", "return ports.load(value, selecting(plugin.loadAppDocumentArchive), onPort);")
    old = once(old, "          }));\n        };\n", "          }), onPort);\n        };\n")
    old = once(old, "entry.readBack.archive(archive, held,", "entry.readBack.archive(archive, replacementCurrent,")
    left, right = "        const loadCommittedArchive = async (value: DocumentArchivePack)", "        const outcome = await entry.readBack.archive("
    return once(old, block(old, left, right), '''        const loadCommittedArchive = async (value: DocumentArchivePack): Promise<boolean> => {
          reuseStarted = true;
          const instanceId = entry.session.instanceId, plugin = entry.plugin;
          const admission: { current?: Readonly<{ commit(): boolean; retire(): Promise<void> }> } = {};
          let committed = false;
          try {
            const loaded = await loadKeptReadbackV1(loadedArchive, {
              bytes: archiveBytes, documentId: entry.documentId, instanceId, plugin, current: replacementCurrent,
            }, async choose => (await loadCommittedArchiveNative(value, choose, loadedArchive === undefined ? undefined : port => { admission.current = port; })) && replacementCurrent(), async () => {
              if ((await plugin.readAppDocumentIdentity(instanceId)).parent_document_id !== entry.documentId) throw new Error("document-backbone.archive-identity-mismatch");
            }, async () => {
              if (!replacementCurrent()) return false;
              if (loadedArchive !== undefined && plugin.readAppDocumentArchive) {
                const read = await plugin.readAppDocumentArchive(instanceId);
                if (!replacementCurrent()) return false;
                if (!documentLoadedWholeV1(value, read)) throw new Error("document-backbone.archive-incomplete");
              }
              return replacementCurrent();
            }, () => { reuseCancelled = true; });
            if (!loaded || !replacementCurrent()) return false;
            if (loadedArchive !== undefined && !admission.current?.commit()) return false;
            committed = true;
            return true;
          } finally {
            if (!committed) await admission.current?.retire();
          }
        };
''')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    live, pinned = args.source.resolve() / HOST, args.checkout.resolve() / HOST
    if live == pinned or not live.is_dir() or not pinned.is_dir():
        raise SystemExit("expected distinct live and pinned renderer trees")
    results = {}
    for relative, revise in ((BINDER, revise_binder), (EVENTS, revise_events), (HELPER, None), (ADMISSION, None)):
        destination = pinned / relative
        current = destination.read_bytes() if destination.exists() else None
        if current is not None and digest(current) == REVISED[relative]:
            continue
        baseline = BASELINES.get(relative)
        if (current is None and baseline is not None) or (current is not None and digest(current) != baseline):
            raise SystemExit(f"pinned provisional-port baseline changed: {relative}")
        source = (live / relative).read_bytes()
        revised = revise(source.decode(), current.decode()).encode() if revise else source
        if digest(revised) != REVISED[relative]:
            raise SystemExit(f"pinned provisional-port output changed: {relative} {digest(revised)}")
        results[relative] = revised
    for relative, result in results.items():
        print(digest(result), relative)
    if args.apply:
        for relative, result in results.items():
            destination = pinned / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(result)


if __name__ == "__main__":
    main()
