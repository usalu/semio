"""📻️ Lets two tabs of the static website follow each other's saves: sibling-tab-changes.py <workspace>"""
import pathlib, sys
root = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder"
module = root / "📻️sibling-tabs/🟦️.ts"
module.parent.mkdir(exist_ok=True)
module.write_text('''import type { StreamMuxEndpointV1 } from "@semio-tech/framework/io/stream-mux";

/** 📻️ The channel on which the static website's local store names the folder a tab has just saved. */
export const SIBLING_TABS_CHANNEL_V1 = "semio-static-changes";

/** 🪪️ The writer name the local store of this realm puts on its own notices. */
export const siblingTabWriterV1 = (): string | undefined => (globalThis as { readonly __semioStoreWriter?: string }).__semioStoreWriter;

/** 👯️ The change stream of a folder on the static website: every save of another tab is one notice, a save of this one is none.
 * @see https://developer.mozilla.org/en-US/docs/Web/API/BroadcastChannel */
export const SIBLING_TABS_ENDPOINT_V1: StreamMuxEndpointV1 = {
  open: (_route, key, handlers, options) => {
    const channel = new BroadcastChannel(SIBLING_TABS_CHANNEL_V1);
    const close = (): void => channel.close();
    channel.onmessage = ({ data }: MessageEvent<{ readonly uri: string; readonly writer: string }>) => {
      if (data.uri === key && data.writer !== siblingTabWriterV1()) void handlers.data?.("changed");
    };
    options?.signal?.addEventListener("abort", close, { once: true });
    queueMicrotask(() => handlers.opened?.("resumed"));
    return { close };
  },
};
''')
folder = root / "🟦️.ts"
text = folder.read_text()
if "sibling-tabs" not in text:
    text = text.replace('''import { setStatus } from''', '''import { SIBLING_TABS_ENDPOINT_V1 } from "./📻️sibling-tabs/🟦️.ts";
import { staticSiteV1 } from "../../../📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🟦️.ts";
import { setStatus } from''', 1)
    old = "  streamMuxEndpoint?.open("
    assert text.count(old) == 1
    text = text.replace(old, "  (staticSiteV1() ? SIBLING_TABS_ENDPOINT_V1 : streamMuxEndpoint)?.open(")
    folder.write_text(text)
