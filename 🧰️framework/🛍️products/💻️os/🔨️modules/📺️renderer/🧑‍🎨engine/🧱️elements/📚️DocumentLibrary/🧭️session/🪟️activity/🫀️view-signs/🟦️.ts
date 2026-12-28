/** 🫀️ The two signs a view gives while a document opens ({@link ../../🟦️.ts | opening signals}): it presents a picture and it reports its camera when asked and once a switch is over. Without them the opening counts as stalled, keeps its cover and reloads the page. */
import { useEffect, useRef } from "../../../../⚛️react-port/🟦️.ts";
import { documentActivityForRootV1 } from "../🟦️.ts";

/** 📷️ Reports the camera as a `tick`, which the opening lets pass; a view without a camera yet reports nothing. */
export type ReportViewCameraV1 = () => void;

/** 🫀️ `root` identifies the shell the view belongs to. */
export function useViewSignsV1(root: object, report: ReportViewCameraV1): void {
  const { currentSignsV1, documentSwitchesV1, onCameraAskedV1 } = documentActivityForRootV1(root);
  const latest = useRef(report);
  latest.current = report;
  useEffect(() => currentSignsV1().present(), [currentSignsV1]);
  useEffect(() => onCameraAskedV1(() => latest.current()), [onCameraAskedV1]);
  useEffect(() => {
    let covered = documentSwitchesV1.current() !== null;
    return documentSwitchesV1.subscribe(() => {
      const now = documentSwitchesV1.current() !== null;
      if (covered && !now) latest.current();
      covered = now;
    });
  }, [documentSwitchesV1]);
}
