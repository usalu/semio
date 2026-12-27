import type { InputOutcomeV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
/** 🪝️ Hands the document of a launch link to the program once it is ready, and again when the fragment changes. */
import { useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { LAUNCH_ACTION_ID, launchLinkNotice, readLaunchLink } from "../🟦️.ts";

export type LaunchLinkHost = Readonly<{
  ready: boolean;
  locale: string;
  program: Readonly<{ controllerId: string; actionIds: readonly string[]; modeIds: readonly string[] }> | null;
  dispatch: (action: Readonly<{ controllerId: string; action: string; args: Readonly<Record<string, string>> }>) => Promise<InputOutcomeV1>;
  changeMode: (modeId: string) => void;
  notify: (text: string, kind: "info" | "warning") => void;
}>;

export function useLaunchLink(host: LaunchLinkHost): void {
  const latest = useRef(host);
  latest.current = host;
  const consumed = useRef<string | null>(null);
  const running = useRef(false);
  const mounted = useRef(false);
  const ready = host.ready && host.program !== null;
  useEffect(() => {
    if (!ready) return;
    mounted.current = true;
    const listen = () => {
      const hash = window.location.hash;
      if (running.current || consumed.current === hash) return;
      consumed.current = null;
      running.current = true;
      const consume = async () => {
        const read = await readLaunchLink(hash);
        if (!mounted.current || window.location.hash !== hash) return;
        const { program, locale, dispatch, changeMode, notify } = latest.current;
        if (read.kind === "none" || program === null) { consumed.current = hash; return; }
        if (read.kind === "refused") { consumed.current = hash; notify(launchLinkNotice(read.reason, locale), "warning"); return; }
        if (!program.actionIds.includes(LAUNCH_ACTION_ID)) { consumed.current = hash; notify(launchLinkNotice("unsupported", locale), "warning"); return; }
        consumed.current = hash;
        const outcome = await dispatch({ controllerId: program.controllerId, action: LAUNCH_ACTION_ID, args: { payload: read.envelope.payload, parameters: JSON.stringify(read.parameters) } });
        if (!mounted.current || window.location.hash !== hash) return;
        if (outcome.kind !== "applied") { notify(launchLinkNotice("failed", locale), "warning"); return; }
        if (read.envelope.mode !== undefined && program.modeIds.includes(read.envelope.mode)) changeMode(read.envelope.mode);
        notify(launchLinkNotice("opened", locale), "info");
      };
      void consume().catch(() => {
        if (mounted.current && window.location.hash === hash) latest.current.notify(launchLinkNotice("failed", latest.current.locale), "warning");
      }).finally(() => {
        running.current = false;
        if (mounted.current && window.location.hash !== hash) listen();
      });
    };
    listen();
    window.addEventListener("hashchange", listen);
    return () => { mounted.current = false; window.removeEventListener("hashchange", listen); };
  }, [ready]);
}
