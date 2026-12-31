/** 🤝️ Shows the {@link ../../🎁️sample-offer/🟦️.tsx | sample offer} while the focused document is untouched and hands a chosen sample to the shell's normal import path. */
import { useState, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { SampleOfferV1 } from "../../🎁️sample-offer/🟦️.tsx";
import { sampleOfferWithdrawnV1, type SampleV1, type ShellSamplesPortV1 } from "../../🎁️sample-offer/🟦️.ts";
import { offerSelectedFilesV1 } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1 } from "../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { programHistoryKeyV1, programHistoryProjectionV1 } from "../🪟️spawned-program/🟦️.ts";
import type { useCoreState } from "../🔶️core/🟦️.tsx";

type Core = ReturnType<typeof useCoreState>;

/** 🤝️ One offer per program session: gone for good once the person edited the document or a window shows work in it. */
export function ShellSampleOfferV1({ port, session, locale, controllerId, historyStore, measures, onAction }: Readonly<{ measures: Core["windowMeasuresByWindowId"]; port: ShellSamplesPortV1; session: NonNullable<Core["session"]>; locale: string; controllerId: string; historyStore: Core["historyStore"]; onAction: Core["onAction"] }>) {
  const touched = useSyncExternalStore(historyStore.subscribe, () => programHistoryProjectionV1(historyStore.get(), programHistoryKeyV1(session), EMPTY_SHELL_HISTORY_PROJECTION_V1).canUndo, () => false);
  const hand = async (sample: SampleV1, files: File[]): Promise<void> => {
    const withdraw = offerSelectedFilesV1(files);
    try {
      const outcome = await onAction({ controllerId, action: sample.action });
      if (outcome.kind === "refused") throw new Error(`sample-import-refused: ${outcome.reason}`);
    } catch (error) {
      withdraw();
      throw error;
    }
  };
  const [withdrawn, setWithdrawn] = useState(false);
  const gone = touched || sampleOfferWithdrawnV1(port.manifest, measures);
  if (gone && !withdrawn) setWithdrawn(true);
  return gone || withdrawn ? null : <SampleOfferV1 port={port} locale={locale} hand={hand} />;
}
