/** ⏳️ The band of documents being created: one polite status row with a bar and Cancel per creation.
 * @see ./🟦️.ts */
import { useSyncExternalStore, type ReactElement } from "react";
import { NoticeActionRow, NoticeStack } from "../🧱️notice-bands/🟦️.tsx";
import { creationCancelTextV1, creationLineV1, creationProgressV1, type CreationProgressV1 } from "./🟦️.ts";

export function CreationProgressBand({ locale, creations = creationProgressV1 }: Readonly<{ locale: string; creations?: CreationProgressV1 }>): ReactElement | null {
  const running = useSyncExternalStore(creations.subscribe, creations.running);
  if (running.length === 0) return null;
  return (
    <NoticeStack role="status" aria-live="polite" data-semio-creation-progress="" className="bottom-[var(--footer-band-height)] right-0 max-w-[90vw]">
      {running.map((creation) => {
        const line = creationLineV1(creation, locale);
        return (
          <NoticeActionRow key={creation.id} text={line} action={creation.cancelling ? null : { label: creationCancelTextV1(locale), onPress: () => creations.cancel(creation.id) }} actionProps={{ "data-semio-creation-cancel": "" }}>
            <progress className="ml-single align-middle" value={creation.done} max={creation.total} aria-label={line} />
          </NoticeActionRow>
        );
      })}
    </NoticeStack>
  );
}
