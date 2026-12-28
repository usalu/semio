// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/📡️EventFeedHost/component.tsx
/** 📰️ `📡️EventFeedHost` — renders an `EventFeedScene`: a scrollable log of `entriesJson` entries
 * (icon + timestamp + title/detail), auto-scrolling to the newest entry while `follow` is set, and
 * dispatching `activateAction` on entry click. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useEffect, useMemo, useRef } from "../⚛️react-port/🟦️.ts";
import { type ComponentSceneHostProps, type EventFeedEntry, type MutationMessage } from "@semio-tech/framework";
import { cn, ContextMenuController, Scrollable, Icon, SharedBorderRow, interactiveHoverFillClass, useLabel, type IconName } from "@semio-tech/ui-react";
import { useReviewMenu } from "../🗣️Interpreter/🖱️surface-menu/review.ts";
import { parseSceneJsonField } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { formatHostTemporalValueV1 } from "@semio-tech/ui-contract/presentation/host-temporal-format";
// #endregion 🔌️Adapters

//#region 🔖️EventFeedHost
//#region EventFeedHost
//#region Helpers
const FEED_TONE_CLASS: Record<string, string> = {
  info: "text-foreground",
  success: "text-success-ink",
  warning: "text-warning-ink",
  error: "text-destructive",
  /** ⚖️ `Severity::Fatal` (contract freeze `26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-
   * CLASS-CONFLICTS` §C1) — bolder than plain `error` since a fatal outcome never partially applied. */
  fatal: "text-destructive font-semibold",
};

/** ⚖️ Mints one {@link EventFeedEntry} from a `MutationMessage` (contract freeze §C2/§C9) — `tone`
 * follows `level` 1:1 (`FEED_TONE_CLASS` covers all four, including `fatal`), `title` stays the raw
 * `code` (a consumer localizes it via `ui.mutation.code.*`, never by parsing `message`), `detail`
 * carries the English prose verbatim. */
export function mintMutationMessageFeedEntry(message: MutationMessage, id: string, timestampMs: number, iconId: IconName = "triangle-alert"): EventFeedEntry {
  return { id, timestampMs, iconId, title: message.code, detail: message.message, tone: message.level };
}
//#endregion Helpers

//#region Component
/** 📰️ Renders an `EventFeedScene`: a scrollable log of `entriesJson` entries (icon + timestamp + title/detail), auto-scrolling to the newest entry while `follow` is set, dispatching `activateAction` on entry click. */
export function EventFeedHost(props: ComponentSceneHostProps) {
  const { node } = props;
  const scene = node.eventFeed;
  const { label, trigger, controller, dispatch } = useReviewMenu("eventFeed", props);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const entries = useMemo(() => {
    if (!scene?.entriesJson) return [] as EventFeedEntry[];
    try {
      return parseSceneJsonField<EventFeedEntry[]>(scene.entriesJson);
    } catch {
      return [];
    }
  }, [scene?.entriesJson]);
  const listRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!scene?.follow) return;
    const list = listRef.current;
    if (!list) return;
    list.scrollTop = list.scrollHeight;
  }, [entries, scene?.follow]);

  if (!scene) return <div className="semio-event-feed-empty">{emptySceneLabel}</div>;

  const activateAction = scene.activateAction;
  const Entry = activateAction ? "button" : "div";
  const entryText = "text-xs [overflow-wrap:anywhere] pointer-fine:truncate";
  return (
    <Scrollable ref={listRef} className="semio-event-feed-host h-full min-h-0 min-w-0 w-full overflow-y-auto overscroll-contain" role="region" aria-label={label} data-surface-id={node.surfaceId}>
      <SharedBorderRow orientation="vertical" framed={false}>
        {entries.map((entry) => (
          <Entry
            key={entry.id}
            data-shared-border-cell=""
            type={activateAction ? "button" : undefined}
            role={activateAction ? undefined : "paragraph"}
            className={cn("flex min-w-0 items-start px-single py-single text-start", activateAction && cn(interactiveHoverFillClass, "min-h-[24px] cursor-pointer pointer-coarse:min-h-[44px]"))}
            onClick={activateAction ? () => dispatch(activateAction, { id: entry.id }) : undefined}
            {...trigger(entry.id)}
          >
            <span aria-hidden className="shrink-0 pe-single">
              <Icon icon={entry.iconId as IconName} size="small" />
            </span>
            <span className="min-w-0 flex-1">
              <span className="flex min-w-0 items-center pointer-coarse:flex-wrap">
                <span title={entry.title} className={cn(entryText, "min-w-0 flex-1 font-medium pointer-coarse:basis-24", entry.tone ? FEED_TONE_CLASS[entry.tone] : undefined)}>{entry.title}</span>
                <span className="ms-auto max-w-full ps-single text-[0.625rem] tabular-nums text-muted-foreground [overflow-wrap:anywhere]">
                  {formatHostTemporalValueV1({ id: entry.id, source: { kind: "epochMs", timestampMs: entry.timestampMs }, format: "time" }, Date.now())}
                </span>
              </span>
              {entry.detail ? <span title={entry.detail} className={cn(entryText, "block text-muted-foreground")}>{entry.detail}</span> : null}
            </span>
          </Entry>
        ))}
      </SharedBorderRow>
      <ContextMenuController {...controller} />
    </Scrollable>
  );
}
//#endregion Component
//#endregion EventFeedHost
//#endregion 🔖️EventFeedHost
