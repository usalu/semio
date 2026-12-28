/** 🫥️ Where a surface shows the pictures still being imported into its document: dimmed, framed with a dashed line at the place
 * and size the layer will have, and named as importing with a way to cancel. It follows the camera and takes no input but that.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Paint2dHost}.
 */

import { useEffect, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, SharedBorderRowCell, useTranslation } from "@semio-tech/ui-react";
import type { ObservedCameraRefV1 } from "../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import { pendingPicturesV1, type PendingPictureV1 } from "../../🛠️ShellHelpers/🫥️pending-picture/🟦️.ts";

export const PAINT2D_PENDING_IMPORT_LABELS = {
  en: { importing: "Importing “{name}”. It is not part of the document yet.", sending: "Sending it to the program: {percent} %", working: "The program is working on it.", progress: "Import progress", cancel: "Cancel import" },
  de: { importing: "„{name}“ wird importiert. Es gehört noch nicht zum Dokument.", sending: "Wird an das Programm übergeben: {percent} %", working: "Das Programm verarbeitet es.", progress: "Fortschritt des Imports", cancel: "Import abbrechen" },
} as const;

/** 🖼️ The pending pictures of the surface `controllerId` on the document `documentId`; `layerIds` are the layers whose pixels it has. */
export function Paint2dPendingImports({ controllerId, documentId, layerIds, camera }: { readonly controllerId: string; readonly documentId: string; readonly layerIds: readonly string[]; readonly camera: ObservedCameraRefV1 }) {
  const { i18n } = useTranslation();
  const text = PAINT2D_PENDING_IMPORT_LABELS[i18n.resolvedLanguage?.split("-")[0] as keyof typeof PAINT2D_PENDING_IMPORT_LABELS];
  const view = useSyncExternalStore(camera.subscribe, () => camera.current, () => camera.current);
  useSyncExternalStore(pendingPicturesV1.subscribe, pendingPicturesV1.version, pendingPicturesV1.version);
  const layers = layerIds.join(" ");
  const version = pendingPicturesV1.version();
  useEffect(() => { pendingPicturesV1.see(controllerId, documentId, layers === "" ? [] : layers.split(" ")); }, [controllerId, documentId, layers, version]);
  const pictures = pendingPicturesV1.shown(controllerId, documentId);
  if (pictures.length === 0 || !text) return null;
  return (
    <>
      {pictures.map((picture) => <PendingFrame key={picture.id} picture={picture} view={view} />)}
      <SharedBorderRow overlay="chip" className="absolute left-1/2 top-20 z-50 max-w-[calc(100%-1rem)] -translate-x-1/2 flex-col gap-1 p-2 text-sm" data-paint2d-pending-import="">
        {pictures.map((picture) => (
          <SharedBorderRowCell key={picture.id}>
            <span role="status">{text.importing.replace("{name}", picture.name)}</span>
            <span aria-hidden="true">{(picture.sent ?? 0) < 1 ? text.sending.replace("{percent}", String(Math.floor((picture.sent ?? 0) * 100))) : text.working}</span>
            <progress data-slot="progress-bar" aria-label={`${text.progress}: ${picture.name}`} {...((picture.sent ?? 0) < 1 ? { value: picture.sent ?? 0, max: 1 } : {})} />
            <button type="button" onClick={picture.cancel}>{text.cancel}</button>
          </SharedBorderRowCell>
        ))}
      </SharedBorderRow>
    </>
  );
}

function PendingFrame({ picture, view }: { readonly picture: PendingPictureV1; readonly view: ObservedCameraRefV1["current"] }) {
  const zoom = view.zoom || 1;
  return (
    <canvas
      aria-hidden="true"
      data-paint2d-pending-picture={`${picture.width}x${picture.height}`}
      className="pointer-events-none absolute z-10 border border-dashed border-muted-foreground opacity-60"
      width={picture.image?.width ?? 1}
      height={picture.image?.height ?? 1}
      style={{ left: `calc(50% + ${-view.x * zoom}px)`, top: `calc(50% + ${-view.y * zoom}px)`, width: picture.width * zoom, height: picture.height * zoom }}
      ref={(canvas) => { if (canvas && picture.image) canvas.getContext("2d")?.drawImage(picture.image, 0, 0); }}
    />
  );
}
