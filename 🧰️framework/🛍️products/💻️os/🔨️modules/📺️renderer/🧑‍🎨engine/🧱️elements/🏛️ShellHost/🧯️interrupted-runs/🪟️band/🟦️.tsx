// #region 🧲️Header
/** 🛎️ The shell's notice of an interrupted tool run: what feeds the local log, and the accessible band offering "Start
 * again" and "Dismiss". The program instance token and the live-tab locks are ephemeral local-only.
 * @see ../🟦️.ts */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useShellProduct } from "../../🛍️product/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import * as React from "../../../⚛️react-port/🟦️.ts";
import { OsShellConfig, type ActionBinding, type BuiltNode, type StoragePort } from "@semio-tech/framework";
import { Button, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { commitInterruptedRunEventV1, interruptedRunOfferV1, interruptedRunRestartV1, readInterruptedRunEventsV1, replayInterruptedRunEventsV1, toolRunPanelUnfinishedV1, type InterruptedRunLogPortV1, type InterruptedRunMarkerV1 } from "../🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️Session
/** 🗝️ The persisted local-only preference holding the log. */
export const INTERRUPTED_RUN_LOG_KEY = "os.tool-run.interrupted-runs";

const BOOT_LOCK_PREFIX = "semio.tool-run.boot.";

const boot = globalThis.crypto.randomUUID();

const handleGenerations = new WeakMap<object, number>();

let handleGeneration = 0;

function generationOf(handle: object): number {
  const known = handleGenerations.get(handle);
  if (known !== undefined) return known;
  handleGenerations.set(handle, ++handleGeneration);
  return handleGeneration;
}

/** 👥️ The page loads that are alive in other tabs, `null` until known; this page holds its own lock until it unloads. */
function useOtherLiveBoots(): ReadonlySet<string> | null {
  const [boots, setBoots] = React.useState<ReadonlySet<string> | null>(null);
  React.useEffect(() => {
    const locks = globalThis.navigator?.locks;
    if (locks === undefined) {
      setBoots(new Set());
      return;
    }
    void locks.request(`${BOOT_LOCK_PREFIX}${boot}`, { ifAvailable: true }, (lock) => (lock === null ? undefined : new Promise<void>(() => undefined)));
    let live = true;
    void locks.query().then((state) => {
      if (live) setBoots(new Set((state.held ?? []).flatMap((lock) => (lock.name?.startsWith(BOOT_LOCK_PREFIX) ? [lock.name.slice(BOOT_LOCK_PREFIX.length)] : [])).filter((other) => other !== boot)));
    });
    return () => {
      live = false;
    };
  }, []);
  return boots;
}
//#endregion 🔖️Session

//#region 🔖️Hook
export type InterruptedRunsInputV1 = Readonly<{
  storage: StoragePort;
  program: Readonly<{ pluginId: string; appId: string; instanceId: number }> | null;
  documentId: string | null;
  instances: readonly Readonly<{ pluginId: string; instanceId: number }>[];
  loadedPlugins: readonly Readonly<{ handle: Readonly<{ pluginId: string }> }>[];
  supervisorById: Readonly<Record<string, unknown>>;
  panel: BuiltNode | undefined;
}>;

export type InterruptedRunOfferStateV1 = Readonly<{ marker: InterruptedRunMarkerV1; restart: ActionBinding | null }>;

/** 🧯️ Feeds the log from the focused program's ToolRun panel and answers the interrupted run to show for it. */
export function useInterruptedRunsV1({ storage, program, documentId, instances, loadedPlugins, supervisorById, panel }: InterruptedRunsInputV1): Readonly<{ offer: InterruptedRunOfferStateV1 | null; dismiss: (marker: InterruptedRunMarkerV1) => void }> {
  const port = React.useMemo((): InterruptedRunLogPortV1 => {
    const config = new OsShellConfig(storage);
    return { read: () => config.getPreference(INTERRUPTED_RUN_LOG_KEY), write: (value) => config.setPreference(INTERRUPTED_RUN_LOG_KEY, value) };
  }, [storage]);
  const [markers, setMarkers] = React.useState(() => replayInterruptedRunEventsV1(readInterruptedRunEventsV1(port)));
  const otherBoots = useOtherLiveBoots();
  const crashCounts = React.useRef(new Map<string, number>());
  const crashedBefore = React.useRef(new Set<string>());
  for (const [pluginId, state] of Object.entries(supervisorById)) {
    if (state !== "crashed") crashedBefore.current.delete(pluginId);
    else if (!crashedBefore.current.has(pluginId)) {
      crashedBefore.current.add(pluginId);
      crashCounts.current.set(pluginId, (crashCounts.current.get(pluginId) ?? 0) + 1);
    }
  }
  const sessionOf = (pluginId: string, instanceId: number): string | null => {
    const handle = loadedPlugins.find((entry) => entry.handle.pluginId === pluginId)?.handle;
    return handle === undefined ? null : `${boot}/${generationOf(handle)}/${crashCounts.current.get(pluginId) ?? 0}/${pluginId}/${instanceId}`;
  };
  const session = program === null || supervisorById[program.pluginId] === "crashed" ? null : sessionOf(program.pluginId, program.instanceId);
  const liveSessions = new Set(instances.filter((instance) => supervisorById[instance.pluginId] !== "crashed").map((instance) => sessionOf(instance.pluginId, instance.instanceId)));
  const unfinished = React.useMemo(() => (panel === undefined ? null : toolRunPanelUnfinishedV1(panel)), [panel]);
  const observed = React.useRef<Readonly<{ panel: BuiltNode; session: string }> | null>(null);
  const toolIds = React.useRef(new Map<string, string>());
  React.useEffect(() => {
    if (program === null || session === null || documentId === null || panel === undefined || unfinished === null) return;
    if (observed.current !== null && observed.current.panel === panel && observed.current.session !== session) return;
    observed.current = { panel, session };
    const scope = `${program.pluginId}/${program.appId}/`;
    if (unfinished.ready !== null) toolIds.current.set(`${scope}${unfinished.ready.label}`, unfinished.ready.toolId);
    setMarkers(commitInterruptedRunEventV1(port, { mutation: "observeRuns", pluginId: program.pluginId, appId: program.appId, documentId, session, ended: unfinished.ended, runs: unfinished.labels.map((label) => ({ label, toolId: toolIds.current.get(`${scope}${label}`) ?? null })) }));
  }, [port, panel, unfinished, session, documentId, program?.pluginId, program?.appId]);
  const dismiss = React.useCallback((marker: InterruptedRunMarkerV1) => {
    setMarkers(commitInterruptedRunEventV1(port, { mutation: "dismissInterruptedRun", pluginId: marker.pluginId, appId: marker.appId, documentId: marker.documentId, label: marker.label }));
  }, [port]);
  const marker = program === null || documentId === null || otherBoots === null ? null : interruptedRunOfferV1(markers, { pluginId: program.pluginId, appId: program.appId, documentId }, (held) => !liveSessions.has(held) && !otherBoots.has(held.slice(0, held.indexOf("/"))));
  return { offer: marker === null || documentId === null ? null : { marker, restart: interruptedRunRestartV1(marker, documentId, unfinished?.ready ?? null) }, dismiss };
}
//#endregion 🔖️Hook

//#region 🔖️Band
const INTERRUPTED_RUN_TEXTS = {
  en: { label: "Interrupted run", message: (run: string) => `“${run}” was interrupted because the page was reloaded. Your files are still here; start it again.`, restart: "Start again", dismiss: "Dismiss" },
  de: { label: "Unterbrochener Lauf", message: (run: string) => `„${run}“ wurde durch das Neuladen der Seite unterbrochen. Ihre Dateien sind noch da; starten Sie erneut.`, restart: "Erneut starten", dismiss: "Ausblenden" },
} as const;

/** 🛎️ A polite status naming the interrupted run; "Start again" appears once the program's panel offers that Start. */
export function InterruptedRunBand(props: Readonly<{ run: string; toolId: string | null; locale: string; onRestart: (() => void) | null; onDismiss: () => void }>): React.ReactElement {
  const { en, de } = INTERRUPTED_RUN_TEXTS;
  const word = (english: string, german: string) => localizedLabelTextV1({ en: english, de: german }, props.locale);
  const texts = { label: word(en.label, de.label), message: (run: string) => word(en.message(run), de.message(run)), restart: word(en.restart, de.restart), dismiss: word(en.dismiss, de.dismiss) };
  const product = useShellProduct();
  const declared = props.toolId === null ? undefined : product.interruptedRunNotices?.[props.toolId];
  const notice = declared === undefined ? undefined : word(declared.en, declared.de);
  return (
    <SharedBorderRow role="status" aria-live="polite" aria-label={texts.label} data-semio-interrupted-run="" className="max-w-[90vw] bg-menu text-sm">
      <SharedBorderRowCell className="px-double py-single"><span id="s-interrupted-run-message">{notice ?? texts.message(props.run)}</span></SharedBorderRowCell>
      {props.onRestart === null ? null : (
        <Button icon="play" type="button" variant="outline" id="s-interrupted-run-restart" onClick={props.onRestart}>
          {texts.restart}
        </Button>
      )}
      <Button icon="x" type="button" variant="outline" id="s-interrupted-run-dismiss" onClick={props.onDismiss}>
        {texts.dismiss}
      </Button>
    </SharedBorderRow>
  );
}
//#endregion 🔖️Band
