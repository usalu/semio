import { createBrowserStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { browserArchiveLaneV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";

const store = await createBrowserStoreV1(await openIndexedRecordStoreV1());
const lane = browserArchiveLaneV1();
const encode = new TextEncoder();
const decode = new TextDecoder();
let epoch: number | undefined;
export const archive = {
  async apply(id: string, operation: string, body: string) {
    if (operation === "claim") return { status: epoch = await store.claim(id), body: "", refusal: null };
    const response = await lane.request(id, operation === "write" ? { method: "PUT", body: encode.encode(body), epoch } : undefined);
    return { status: response.status, body: await response.text(), refusal: response.headers.get("X-Semio-Refusal") };
  },
  async checkpoints(id: string) {
    const current = await store.read(id), previous = await store.previous(id);
    return { revision: current?.revision, current: decode.decode(current?.bytes), previous: decode.decode(previous ?? undefined) };
  },
};
