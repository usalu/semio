"""🚫️ Prepare the typed archive-size refusal and poll cadence on the verified retained shell."""
import argparse
import hashlib
from pathlib import Path

CHANNEL = Path("🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts")
POLL_HOST = CHANNEL.parent.parent / "🗃️archive-load-host/🟦️.ts"
ELEMENTS = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
OPEN = ELEMENTS / "🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts"
OWNER = OPEN.parent / "🔏️archive-owner/🟦️.ts"
STATUS = ELEMENTS / "🛠️ShellHelpers/💾️saved-state/📏️document-size/🚦️status.ts"
BASELINES = {
    CHANNEL: "46a3a528ff3d01be9e3aedaf3be84def650946ed25ea7302b1fd1af016881a59",
    POLL_HOST: "d2663e7763ef98bc952ae94396db1ecb0c57c0f2ac917e9aa1067f345fec511e",
    OPEN: "2c20d596650782d37e396a364d0801aa07c04f910f86a478bbcbd6db0ea1462e",
    OWNER: "f6863e32f1bc77b42e0122ee01f36e9f6a3811459709ccabf651be6fd555599e",
    STATUS: None,
}
REVISED = {
    CHANNEL: "22cdec391065e506b2eec09e3e973c21e0167e67564fb31adb540ec6adb26f8e",
    POLL_HOST: "005018d379f7d16e5a4d41190702e74272c8c16daaeedfed731f6d13a073e313",
    OPEN: "98eab20fb571c107c210120d5076e0483c8da604390e86d7f0d0c22883164082",
    OWNER: "ecc4d98936820a74371a5ac99c96c84fe6b65267d83f9626a2737da3ecb06743",
    STATUS: "fcdbde34d2f61bf9a3cad6002486f97ea9923969623f40b97048e7aedcb1947b",
}
WITH_CANCEL_WAKEUP = {
    CHANNEL: "e146558603eb7074e1dad0edcac9ebacec8673645b7f02f6c8591d8083f54c9c",
    POLL_HOST: "07a526802aae4028bf9bacb7a5beae5793bce6b07405eff90fbc35c2fde2f832",
}
HOST = ELEMENTS / "🏛️ShellHost"
KEPT = {
    HOST / "🧵️backbone-worker/📬️document-event-messages/🟦️.ts": "4f9a12eff421d040e957ada1ab24c52375918060b6e0c982acac57a759c98723",
    HOST / "📥️kept-readback/🟦️.ts": "6e4827b684eacc237f4834440be99de73708c812fd1614ff92da731ed1a00780",
    HOST / "🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts": "465a7f11c4eb22f6d125e3055a202ed5c3f45ca403ba014f3d93fa6a2a099ab5",
}
LIVE = {
    OWNER: "ecc4d98936820a74371a5ac99c96c84fe6b65267d83f9626a2737da3ecb06743",
    STATUS: "fcdbde34d2f61bf9a3cad6002486f97ea9923969623f40b97048e7aedcb1947b",
}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"overlay anchor differs: {old.strip()[:100]}")
    return text.replace(old, new, 1)


def revise(relative, old, live):
    if relative == CHANNEL:
        old = once(old, 'import { channelLabel, throwOnFault } from "../🧯️reply-faults/🟦️.ts";', 'import { channelLabel } from "../🧯️reply-faults/🟦️.ts";')
        old = once(old, "    throwOnFault(frames, label);", """    const failure = frames.find((frame): frame is Extract<AppFrameValue, { readonly Error: unknown }> => "Error" in frame);
    if (failure) throw new DocumentArchiveFaultError(`${label}: ${faultDisplayMessage(failure.Error.fault, decodePackValue)}`, decodeFaultFromWire(failure.Error.fault, decodePackValue));""")
        old = once(old, "        if (answer.status) {\n          if (completed ===", "        const advanced = (answer.status?.completed ?? completed) > completed;\n        if (answer.status) {\n          if (completed ===")
        return once(old, "await nextArchivePollTurnV1();", "await nextArchivePollTurnV1(advanced);")
    if relative == POLL_HOST:
        old = once(old, "import { unthrottledPause }", "import { hostContinuations, unthrottledPause }")
        return once(old, "nextArchivePollTurnV1(): Promise<void> {\n  return unthrottledPause(32);", "nextArchivePollTurnV1(advanced: boolean): Promise<void> {\n  return advanced ? hostContinuations.yieldContinuation() : unthrottledPause(32);")
    if relative == OPEN:
        old = once(old, 'import { readOwnedDocumentArchiveV1 } from "./🔏️archive-owner/🟦️.ts";', 'import { acceptArchiveSizeRefusalV1, readOwnedDocumentArchiveV1 } from "./🔏️archive-owner/🟦️.ts";')
        return once(old, "        const archive = await readOwnedDocumentArchiveV1(plugin, entry, runtimeKey, openDocumentSessionsRef.current);", """        const archive = await readOwnedDocumentArchiveV1(plugin, entry, runtimeKey, openDocumentSessionsRef.current).catch((error: unknown) => {
          if (acceptArchiveSizeRefusalV1(error, entry, runtimeKey, openDocumentSessionsRef.current,
            status => dispatch({ type: "SET_SYNC_STATUS_FOR_DOCUMENT", documentId: runtimeKey, status }),
            () => showTransientNoticeRef.current(saveFailureTextV1({ code: "document-too-large" }, uiLocaleRef.current), "error", "shell.document-too-large"))) return null;
          throw error;
        });""")
    return live.decode()


def prepare(live, pinned):
    results = {}
    cancellation_files = [digest((pinned / relative).read_bytes()) == expected for relative, expected in WITH_CANCEL_WAKEUP.items()]
    if any(cancellation_files) and not all(cancellation_files):
        raise ValueError("The archive transfer and its cancellation poll host must be reviewed together")
    for relative, expected in KEPT.items():
        target = pinned / relative
        if not target.exists() or digest(target.read_bytes()) != expected:
            raise ValueError(f"kept-readback overlay differs: {relative}")
    for relative, expected in LIVE.items():
        data = (live / relative).read_bytes()
        if digest(data) != expected:
            raise ValueError(f"reviewed live source changed: {relative} {digest(data)}")
    for relative, baseline in BASELINES.items():
        target = pinned / relative
        original = target.read_bytes() if target.exists() else None
        actual = digest(original) if original is not None else None
        if actual == REVISED[relative] or (relative in WITH_CANCEL_WAKEUP and actual == WITH_CANCEL_WAKEUP[relative]):
            continue
        if actual != baseline:
            raise ValueError(f"pinned baseline differs: {relative} {actual}")
        source = (live / relative).read_bytes() if relative in LIVE else b""
        result = revise(relative, original.decode() if original is not None else "", source).encode()
        if relative in REVISED and digest(result) != REVISED[relative]:
            raise ValueError(f"overlay output differs: {relative} {digest(result)}")
        results[relative] = result
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    live, pinned = args.source.resolve(), args.checkout.resolve()
    if live == pinned or not live.is_dir() or not pinned.is_dir():
        raise SystemExit("expected distinct live and pinned workspaces")
    results = prepare(live, pinned)
    for path, data in results.items():
        print(f"{digest(data)} {path}")
    if args.apply:
        for path, data in results.items():
            dest = pinned / path
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)


if __name__ == "__main__":
    main()
