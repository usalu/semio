import type { BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { decodeBrowserActorHostEffectsV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";

type Notice = Extract<BackboneWorkerResponse, { readonly kind: "browser-actor-typed-download" }>;
export type CapturedSignedDownloadNotice = Readonly<{
  runtimeKey: string;
  message: Notice;
  effects: ReturnType<typeof decodeBrowserActorHostEffectsV1>;
}>;

/** 📥 Holds authenticated typed notices until the Shell can present their original owner. */
export class SignedDownloadNoticeInbox {
  private readonly pending = new Map<string, CapturedSignedDownloadNotice>();
  private handler?: (notice: CapturedSignedDownloadNotice) => boolean;

  offer(runtimeKey: string, message: Notice): void {
    const effects = decodeBrowserActorHostEffectsV1([message.notice]);
    const effect = effects[0];
    if (effects.length !== 1 || typeof effect !== "object" || !("downloadTypedOperation" in effect)) {
      throw new Error("signed-download-notice.invalid");
    }
    const { receiver, operation, generation, sequence, attempt } = effect.downloadTypedOperation.origin;
    const key = JSON.stringify([runtimeKey, message.clientInstanceId, message.activationGeneration, receiver, operation, generation, sequence, attempt]);
    if (this.pending.has(key) || this.pending.size >= 64) return;
    this.pending.set(key, { runtimeKey, message, effects });
    this.flush();
  }

  bind(handler: (notice: CapturedSignedDownloadNotice) => boolean): () => void {
    this.handler = handler;
    this.flush();
    return () => { if (this.handler === handler) this.handler = undefined; };
  }

  private flush(): void {
    const deliver = this.handler;
    if (deliver === undefined) return;
    for (const [key, notice] of this.pending) {
      if (deliver(notice)) this.pending.delete(key);
    }
  }
}
