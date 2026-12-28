import { useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { downloadMediaExportBytes } from "../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { parseWorldPictureRequest, renderWorldPicture, startWorldPictureDelivery, type WorldPictureStatus, type WorldPictureView } from "../🟦️.ts";

type Schedule = (run: () => void) => () => void;

/** 🖼️ Runs new requests through the same cancellation and download owner. */
export function usePictureDeliveryV1(request: unknown, ready: boolean, getView: () => WorldPictureView, schedule: Schedule, onStatus: (status: WorldPictureStatus | null) => void): void {
  const served = useRef<string | null | undefined>(undefined), picture = parseWorldPictureRequest({ pictureRequest: request }), id = picture?.id;
  useEffect(() => {
    if (!ready) return;
    const first = served.current === undefined;
    if (first) { served.current = id ?? null; if (!picture) onStatus(null); return; }
    if (!picture) { served.current = null; onStatus(null); return; }
    if (id === served.current) return;
    return startWorldPictureDelivery({
      schedule,
      render: () => renderWorldPicture(getView(), picture),
      save: async (blob, live) => { const bytes = new Uint8Array(await blob.arrayBuffer()); if (live()) await downloadMediaExportBytes(picture.filename, "image/png", bytes); },
      onStatus: (status) => { if (status === null) served.current = id ?? null; onStatus(status); },
    });
  }, [ready, id, getView, schedule, onStatus]);
}
