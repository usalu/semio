/** 🫥️ Where a surface shows the pictures still being imported into its document: dimmed, framed with a dashed line at the place
 * and size the layer will have, and named as importing with a way to cancel. It follows the camera and takes no input but that.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Paint2dHost}.
 */

import { useCallback, useContext, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import type { ObservedCameraRefV1 } from "../../📐️Canvas2dHost/📷️camera-math/🟦️.ts";
import type { PendingPictureV1 } from "../../🛠️ShellHelpers/🫥️pending-picture/🟦️.ts";
import { ImportProgressV1, PendingPictureTargetContext, usePendingPicturesV1 } from "../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";

export function Paint2dPendingImports({ documentId, camera, locale }: { documentId: string; camera: ObservedCameraRefV1; locale: string }) {
  const target = useContext(PendingPictureTargetContext);
  const pictures = usePendingPicturesV1(target, documentId);
  if (!pictures.length) return null;
  return <>
    {pictures.map(picture => picture.image && <PendingFrame key={picture.id} image={picture.image} picture={picture} camera={camera} />)}
    {!target?.progressInWindow && <ImportProgressV1 pictures={pictures} locale={locale} />}
  </>;
}

function PendingFrame({ picture, image, camera }: { picture: PendingPictureV1; image: ImageBitmap; camera: ObservedCameraRefV1 }) {
  const view = useSyncExternalStore(camera.subscribe, () => camera.current, () => camera.current);
  const draw = useCallback((canvas: HTMLCanvasElement | null) => { canvas?.getContext("2d")?.drawImage(image, 0, 0); }, [image]);
  const zoom = view.zoom || 1;
  return (
    <canvas
      aria-hidden="true"
      data-paint2d-pending-picture={`${picture.width}x${picture.height}`}
      className="pointer-events-none absolute z-10 border border-dashed border-muted-foreground opacity-60"
      width={image.width}
      height={image.height}
      style={{ left: `calc(50% + ${-view.x * zoom}px)`, top: `calc(50% + ${-view.y * zoom}px)`, width: picture.width * zoom, height: picture.height * zoom }}
      ref={draw}
    />
  );
}
