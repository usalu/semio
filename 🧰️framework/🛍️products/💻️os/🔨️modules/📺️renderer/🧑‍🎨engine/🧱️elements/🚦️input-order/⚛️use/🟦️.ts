/** ⚛️ The React side of the held input: one place that waits for the screen to show a settled command, then hands the held inputs over in order, or drops them with a notice. */
import { useContext, useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { TransientNoticePortContext, type RaiseTransientNotice } from "../../🏛️ShellHost/🍞️transient-notice/📣️port/🟦️.ts";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { heldQueueOfV1, type InputBarrierV1 } from "../🟦️.ts";

const NOTICES = {
  failed: {
    en: "The command before them failed, so your last inputs were not used.",
    de: "Der Befehl davor ist fehlgeschlagen, deshalb wurden die letzten Eingaben nicht verwendet.",
  },
  full: {
    en: "Too much input while the last command was still running; part of it was not used.",
    de: "Zu viele Eingaben, während der letzte Befehl noch lief; ein Teil wurde nicht verwendet.",
  },
  off: {
    en: "The control is switched off after the last command. Your input was skipped.",
    de: "Das Element ist nach dem letzten Befehl ausgeschaltet. Deine Eingabe wurde übersprungen.",
  },
  gone: {
    en: "The original control is no longer there. Your input was skipped.",
    de: "Das ursprüngliche Element ist nicht mehr da. Deine Eingabe wurde übersprungen.",
  },
} as const;

/** 🚿️ Flushes the queue of `barrier` after every settled command, in the task after that commit, when every effect has put its listeners back and the 3D scene has taken its new handlers; `raise` overrides the surrounding shell's notice. Answers the queue. */
export function useHeldInputFlushV1(barrier: InputBarrierV1, language: string | undefined, raise?: RaiseTransientNotice) {
  const surrounding = useContext(TransientNoticePortContext);
  const [settled, setSettled] = useState<{ readonly turn: number; readonly failed: boolean }>({ turn: 0, failed: false });
  const notice = useRef<(kind: keyof typeof NOTICES) => void>(() => undefined);
  notice.current = (kind) => (raise ?? surrounding)?.(localizedLabelTextV1(NOTICES[kind], language ?? ""), "warning");
  const queue = heldQueueOfV1(barrier);
  queue.overflown = () => notice.current("full");

  useEffect(() => barrier.subscribe((failed) => {
    const render = () => setSettled((previous) => ({ turn: previous.turn + 1, failed }));
    if (queue.held.size() > 0) return render();
    setTimeout(() => {
      queue.committing.now = false;
      if (queue.held.size() > 0) render();
    }, 0);
  }), [barrier, queue]);

  useEffect(() => {
    if (settled.turn === 0) return;
    setTimeout(() => {
      queue.committing.now = false;
      if (settled.failed) {
        if (queue.held.drop() > 0) notice.current("failed");
        return;
      }
      queue.held.flush((entry) => {
        const delivery = entry.deliver();
        if (delivery !== "used") notice.current(delivery);
      });
    }, 0);
  }, [settled, queue]);

  return queue;
}
