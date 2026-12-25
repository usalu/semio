/** 🪝️ Hands the document of a launch link to the program once it is ready, and again when the fragment changes. */
import { useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { LAUNCH_ACTION_ID, launchLinkNotice, readLaunchLink } from "../🟦️.ts";

export type LaunchLinkHost = Readonly<{
  ready: boolean;
  locale: string;
  program: Readonly<{ controllerId: string; actionIds: readonly string[]; modeIds: readonly string[] }> | null;
  dispatch: (action: Readonly<{ controllerId: string; action: string; args: Readonly<Record<string, string>> }>) => unknown;
  changeMode: (modeId: string) => void;
  notify: (text: string, kind: "info" | "warning") => void;
}>;

export function useLaunchLink(host: LaunchLinkHost): void {
  const latest = useRef(host);
  latest.current = host;
  const consumed = useRef<string | null>(null);
  const ready = host.ready && host.program !== null;
  useEffect(() => {
    if (!ready) return;
    const consume = async () => {
      const hash = window.location.hash;
      if (consumed.current === hash) return;
      consumed.current = hash;
      const read = await readLaunchLink(hash);
      const { program, locale, dispatch, changeMode, notify } = latest.current;
      if (read.kind === "none" || program === null) return;
      if (read.kind === "refused") return notify(launchLinkNotice(read.reason, locale), "warning");
      if (!program.actionIds.includes(LAUNCH_ACTION_ID)) return notify(launchLinkNotice("unsupported", locale), "warning");
      await dispatch({ controllerId: program.controllerId, action: LAUNCH_ACTION_ID, args: { payload: read.envelope.payload, parameters: JSON.stringify(read.parameters) } });
      if (read.envelope.mode !== undefined && program.modeIds.includes(read.envelope.mode)) changeMode(read.envelope.mode);
      notify(launchLinkNotice("opened", locale), "info");
    };
    const listen = () => void consume().catch((error: unknown) => console.error("[os-shell] launch link failed", error));
    listen();
    window.addEventListener("hashchange", listen);
    return () => window.removeEventListener("hashchange", listen);
  }, [ready]);
}
