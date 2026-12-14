/** 🧾️ Joins one held child's guest-render receipt to the signed Native document scope. */
import { EventEmitter, once } from "node:events";
import { blake3Hex } from "../../../../../../../🧰️framework/🔨️modules/🔏️hash/🟦️.ts";

type Scope = Readonly<{ pid: number; stateScopeId: string; spaceId: string; documentId: string; recheckState: () => Promise<void>; isLive: () => boolean }>;
type Request = Readonly<{ pid: number; stateScopeId: string; spaceId: string; documentId: string }>;
const linePattern = /^\[TRACE\] native-document-surface stage=guest-rendered instance=(0|[1-9][0-9]*) generation=(0|[1-9][0-9]*) document=([a-f0-9]{64}) surface=([a-f0-9]{64}) window=([a-f0-9]{64})$/u;
const presentedPattern = /^\[TRACE\] native-document-surface stage=presented instance=(0|[1-9][0-9]*) generation=(0|[1-9][0-9]*) frame=(0|[1-9][0-9]*) physical=macos:([1-9][0-9]*) document=([a-f0-9]{64}) surface=([a-f0-9]{64}) window=([a-f0-9]{64})$/u;

/** 🔏️ Matches the guest's BLAKE3 over length-prefixed UTF-8 domain and value. */
export function nativeReceiptDigestV1(domain: string, value: string): string {
    const encoder = new TextEncoder(), parts = [encoder.encode(domain), encoder.encode(value)];
    const total = parts.reduce((sum, bytes) => sum + 8 + bytes.length, 0), input = new Uint8Array(total);
    const view = new DataView(input.buffer); let offset = 0;
    for (const bytes of parts) { view.setBigUint64(offset, BigInt(bytes.length), true); offset += 8; input.set(bytes, offset); offset += bytes.length; }
    return blake3Hex(input);
}

/** 🪪️ Retains only closed receipt scalars supplied by the exact still-held child pipe. */
export function nativeDocumentReceiptPortV1(scope: Scope) {
    if (!Number.isSafeInteger(scope.pid) || scope.pid < 2 || !scope.stateScopeId || !scope.spaceId || !scope.documentId) throw Error("Exact Native child and signed State scope required");
    const expected = nativeReceiptDigestV1("native-document/v1", scope.documentId), matches = new Set<string>();
    const receipts = new EventEmitter();
    let failed = false, foreignLines = 0, presented: Readonly<{identity:string;frame:bigint;physical:string}> | undefined;
    return Object.freeze({
        accept(pid: number, line: string): void {
            try {
                if (failed) return;
                if (pid !== scope.pid || !scope.isLive()) { failed = true; return; }
                if (line.length > 512) { failed = true; return; }
                const matched = linePattern.exec(line), shown = presentedPattern.exec(line), match = matched ?? shown; if (!match) { failed = true; return; }
                const instance = Number(match[1]), generation = BigInt(match[2]!);
                if (!Number.isSafeInteger(instance) || instance > 0xffff_ffff || generation > 0xffff_ffff_ffff_ffffn) { failed = true; return; }
                const offset = shown ? 2 : 0;
                if (match[3 + offset] !== expected) {
                    if (shown || ++foreignLines > 1024) failed = true;
                    return;
                }
                const identity = [match[1], match[2], match[4 + offset], match[5 + offset]].join(":");
                if (!shown) {
                    matches.add(identity);
                    if (matches.size > 1) failed = true;
                    return;
                }
                const frame = BigInt(shown[3]!), physical = shown[4]!;
                if (frame > 0xffff_ffff_ffff_ffffn || BigInt(physical) > 0xffff_ffffn || presented && (presented.identity !== identity || presented.physical !== physical || frame < presented.frame)) { failed = true; return; }
                presented = {identity, frame, physical};
            } finally {
                receipts.emit("received");
            }
        },
        async waitPresented(request: Request, signal: AbortSignal): Promise<string> {
            for (;;) {
                signal.throwIfAborted();
                if (failed || !scope.isLive() || request.pid !== scope.pid || request.stateScopeId !== scope.stateScopeId || request.spaceId !== scope.spaceId || request.documentId !== scope.documentId) throw Error("Exact held Native presentation required");
                if (presented && matches.size === 1 && !matches.has(presented.identity)) throw Error("Native presentation identity differs");
                if (presented && matches.size === 1 && matches.has(presented.identity)) {
                    const physical = presented.physical;
                    await scope.recheckState(); signal.throwIfAborted();
                    if (failed || !scope.isLive() || !presented || presented.physical !== physical || !matches.has(presented.identity) || matches.size !== 1) throw Error("Native presentation changed");
                    return physical;
                }
                try {
                    await once(receipts, "received", {signal});
                } catch (error) {
                    signal.throwIfAborted();
                    throw error;
                }
            }
        },
        async verifyPresented(request: Request & Readonly<{windowId:string}>, signal: AbortSignal): Promise<boolean> {
            signal.throwIfAborted();
            if (failed || !scope.isLive() || request.pid !== scope.pid || request.stateScopeId !== scope.stateScopeId || request.spaceId !== scope.spaceId || request.documentId !== scope.documentId) return false;
            await scope.recheckState(); signal.throwIfAborted();
            return !failed && scope.isLive() && matches.size === 1 && presented !== undefined && matches.has(presented.identity) && request.windowId === presented.physical;
        },
        async verifyDocument(request: Request, signal: AbortSignal): Promise<boolean> {
            signal.throwIfAborted();
            if (failed || !scope.isLive() || request.pid !== scope.pid || request.stateScopeId !== scope.stateScopeId || request.spaceId !== scope.spaceId || request.documentId !== scope.documentId) return false;
            await scope.recheckState(); signal.throwIfAborted();
            return !failed && scope.isLive() && matches.size === 1;
        },
    });
}
