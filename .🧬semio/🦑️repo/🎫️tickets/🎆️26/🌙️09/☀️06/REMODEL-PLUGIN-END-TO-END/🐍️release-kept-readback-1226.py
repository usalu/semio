"""📥️ Carry the live exact-reuse helper through the retained release renderer's attachment port."""

import argparse
import hashlib
from pathlib import Path


HOST = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost")
HELPER = Path("📥️kept-readback/🟦️.ts")
HELPER_BASELINE = "86ec3fce10a47c5cfda10675b7aa33c6fbe2fb71130eca65e1debb0fad1059cd"
HELPER_REVISED = "6e4827b684eacc237f4834440be99de73708c812fd1614ff92da731ed1a00780"
VERIFY = Path("📥️kept-readback/verification.ts")
VERIFY_BASELINE = "6042db2aae962f803d6b3e8e225164d75aff1e40eacedbda03457706ad1580cf"
VERIFY_REVISED = "5fd26b889d90c6958a2f782f11763769b0e9fc6bc69b657255ee56083d4841a3"
RECOVERY = Path("🛟️browser-recovery/🟦️.ts")
TYPES = Path("🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts")
TRANSFER = Path("📤️document-transfer-tabs/🔶️scope/🟦️.tsx")
OPEN = Path("🗄️shell-uri-documents/🔸️open-document/🟦️.ts")
EVENTS = Path("🧵️backbone-worker/📬️document-event-messages/🟦️.ts")
EXPECTED = {
    TYPES: "0ed6881454aa9f9aa2aef7ea795d18c46b86aab3a40d5d6657642ebd86c59c6d",
    TRANSFER: "df3b18f0e8e64783211f9444f858412040f70fff2a084be8ee783f67e9c1ed83",
    OPEN: "ba3b070750f162e126dffdee920bf16d9d148c6f3bc4811b5a41bcf45ce0a5b1",
    EVENTS: "2a1a64f5c6eb65a8d66aa5201fcc3118d0f537cebc1f75e9f498d0ed190c78fd",
}
REVISED = {
    TYPES: "2ea082890ad5c9b8164bb8fa37bbd0a3489431e9455c88e8d34370769e6b0fb5",
    TRANSFER: "c48541fa5bf792d5d629954da01c1472db6b27c0e2aaeb52b9d9bee33c1de35e",
    OPEN: "2c20d596650782d37e396a364d0801aa07c04f910f86a478bbcbd6db0ea1462e",
    EVENTS: "deac9e259b340c456ee7c841a384fd01f5c1e080ff4aba925c637c749be8e01f",
}
FOLLOWED = {
    EVENTS: "4f9a12eff421d040e957ada1ab24c52375918060b6e0c982acac57a759c98723",
    OPEN: "98eab20fb571c107c210120d5076e0483c8da604390e86d7f0d0c22883164082",
}


def replace(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"release renderer anchor changed: {old.strip()[:100]}")
    return text.replace(old, new, 1)


def change(relative, text):
    if relative == TYPES:
        witness = 'import("../../📥️kept-readback/🟦️.ts").LoadedArchiveWitnessV1'
        text = replace(text, "  readonly programHoldsDocument?: boolean;", f"  readonly programHoldsDocument?: boolean;\n  readonly loadedArchive?: {witness};")
        return replace(text, "  readBack: FolderReadBackRouteV1<DocumentArchivePack>;", f"  readBack: FolderReadBackRouteV1<DocumentArchivePack>;\n  loadedArchive?: {witness};")
    if relative == TRANSFER:
        old = '      receipt = await core.openDocumentRef.current({ documentId: document.documentId, schema: document.schema }, [localCatalogBindingV1(document)], { plugin: handle, session:'
        return replace(text, old, old.replace('plugin: handle, session:', 'plugin: handle, loadedArchive: { bytes, documentId: identity.parent_document_id, instanceId, plugin: handle, current: () => !task.signal.aborted }, session:'))
    if relative == OPEN:
        old = "readBack: new FolderReadBackRouteV1<DocumentArchivePack>(persistence, target?.programHoldsDocument === true), creationMount"
        return replace(text, old, old.replace(", creationMount", ", ...(target?.loadedArchive === undefined ? {} : { loadedArchive: target.loadedArchive }), creationMount"))
    text = ('import { loadKeptReadbackV1 } from "../../📥️kept-readback/🟦️.ts";\n'
            'import { documentLoadedWholeV1 } from "../../📥️kept-readback/verification.ts";\n' + text)
    text = replace(text, '    const archiveBytes = event.archive;', '    const archiveBytes = event.archive;\n    const loadedArchive = entry.loadedArchive;\n    delete entry.loadedArchive;')
    text = replace(text, '  } else if (event.kind === "documentArchiveAbsent") {', '  } else if (event.kind === "documentArchiveAbsent") {\n    delete entry.loadedArchive;')
    text = replace(text, "        const ports = documentArchivePorts(entry.plugin, entry.session, held, entry.cancel?.signal);", """        let reuseCancelled = false;
        const ports = documentArchivePorts(entry.plugin, entry.session, () => held() && !reuseCancelled, entry.cancel?.signal);""")
    start = text.index("        const loadCommittedArchive = async (value: DocumentArchivePack): Promise<boolean> => {")
    end = text.index("        const outcome = await entry.readBack.archive(", start)
    original = text[start:end]
    native = replace(original, "const loadCommittedArchive = async (value: DocumentArchivePack)", "const loadCommittedArchiveNative = async (value: DocumentArchivePack, choose?: (native: () => Promise<void>) => Promise<void>)")
    native = replace(native, "          const subtle = globalThis.crypto?.subtle;", """          const plugin = entry.plugin, instanceId = entry.session.instanceId;
          type NativeLoader = NonNullable<typeof plugin.loadAppDocumentArchive>;
          const selecting = (loader?: NativeLoader): NativeLoader | undefined => choose === undefined ? loader : async (target, archive, signal, progress) => {
            if (target !== instanceId) { reuseCancelled = true; return; }
            await choose(async () => {
              if (loader === undefined) throw new Error("document-backbone.archive-loader-unavailable");
              await loader(target, archive, signal, progress);
            });
          };
          const subtle = globalThis.crypto?.subtle;""")
    native = replace(native, "return ports.load(value);", "return ports.load(value, selecting(plugin.loadAppDocumentArchive));")
    native = replace(native, "return ports.load(value, async (instanceId) => {", "return ports.load(value, selecting(async (instanceId) => {")
    native = replace(native, "          });\n        };\n", "          }));\n        };\n")
    reuse = """        const loadCommittedArchive = async (value: DocumentArchivePack): Promise<boolean> => {
          const instanceId = entry.session.instanceId, plugin = entry.plugin;
          const current = () => held() && entry.session.instanceId === instanceId && entry.plugin === plugin && entry.heldArchive === archiveBytes && !entry.persistence.edited && entry.cancel?.signal.aborted !== true;
          const incoming = { bytes: archiveBytes, documentId: entry.documentId, instanceId, plugin, current };
          return loadKeptReadbackV1(loadedArchive, incoming,
            async choose => (await loadCommittedArchiveNative(value, choose)) && !reuseCancelled,
            async () => {
              if ((await plugin.readAppDocumentIdentity(instanceId)).parent_document_id !== entry.documentId) throw new Error("document-backbone.archive-identity-mismatch");
            }, async () => {
              if (loadedArchive !== undefined && plugin.readAppDocumentArchive && !documentLoadedWholeV1(value, await plugin.readAppDocumentArchive(instanceId))) throw new Error("document-backbone.archive-incomplete");
            }, () => { reuseCancelled = true; });
        };
"""
    return replace(text, original, native + reuse)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    source, pinned = args.source.resolve() / HOST, args.checkout.resolve() / HOST
    if source == pinned or not source.is_dir() or not pinned.is_dir():
        raise SystemExit("expected distinct live and pinned renderer trees")
    results = {}
    for relative, expected in EXPECTED.items():
        current = (pinned / relative).read_bytes()
        incoming = sha(current)
        wanted = REVISED[relative]
        if incoming == wanted or incoming == FOLLOWED.get(relative):
            continue
        if incoming != expected:
            raise SystemExit(f"pinned renderer baseline changed: {relative} {incoming}")
        revised = change(relative, current.decode()).encode()
        if sha(revised) != wanted:
            raise SystemExit(f"pinned renderer result changed: {relative} {sha(revised)}")
        results[relative] = revised
    destination = pinned / HELPER
    if destination.exists():
        if sha(destination.read_bytes()) not in (HELPER_BASELINE, HELPER_REVISED):
            raise SystemExit(f"pinned witness helper already differs: {HELPER}")
    else:
        helper = (source / HELPER).read_bytes()
        if sha(helper) != HELPER_REVISED:
            raise SystemExit("reviewed live witness comparator changed")
        results[HELPER] = helper
    destination = pinned / VERIFY
    previous = sha(destination.read_bytes()) if destination.exists() else None
    if previous != VERIFY_REVISED:
        if previous not in (None, VERIFY_BASELINE):
            raise SystemExit(f"pinned witness helper already differs: {VERIFY}")
        recovery = (source / RECOVERY).read_text()
        start = recovery.index("type Members =")
        end = recovery.index("\n}\n", recovery.index("export function documentLoadedWholeV1", start)) + 3
        declaration = 'import type { DocumentArchivePack, OwnedDocumentMemberPackEntry } from "@semio-tech/framework/wire-contracts";'
        verifier = (declaration + "\n\n" + recovery[start:end]).encode()
        if declaration not in recovery or sha(verifier) != VERIFY_REVISED:
            raise SystemExit("reviewed archive member verifier changed")
        results[VERIFY] = verifier
    if args.apply:
        for relative, revised in results.items():
            destination = pinned / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(revised)
    for relative, revised in results.items():
        print(sha(revised), relative)


if __name__ == "__main__":
    main()
