// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/🌳️GraphTimelineHost/component.tsx
/** 🕰️ `🌳️GraphTimelineHost` — the graph-history/checkpoint timeline scene host: renders a
 * `HistoryTable` from the program-supplied `columnsJson` and dispatches `checkoutCheckpoint` on row
 * selection. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useContext, useMemo } from "../⚛️react-port/🟦️.ts";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { childElementId, ContextMenuController, Scrollable, HistoryTable, useLabel, type HistoryColumn } from "@semio-tech/ui-react";
import { useReviewMenu } from "../🗣️Interpreter/🖱️surface-menu/review.ts";
import { parseSceneJsonField, WindowInstanceIdContext } from "../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️GraphTimelineHost
//#region GraphTimelineHost
export function GraphTimelineHost(props: ComponentSceneHostProps) {
  const { node, onAction } = props;
  const scene = node.graphTimeline;
  const windowInstanceId = useContext(WindowInstanceIdContext);
  const { label, trigger, controller } = useReviewMenu("graphTimeline", props);
  const emptySceneLabel = useLabel("ui.host.emptyScene");
  const columns = useMemo(() => {
    if (!scene) return [] as HistoryColumn[];
    try {
      return parseSceneJsonField<HistoryColumn[]>(scene.columnsJson);
    } catch {
      return [];
    }
  }, [scene]);

  if (!scene) return <div className="semio-graph-timeline-empty">{emptySceneLabel}</div>;

  return (
    <Scrollable orientation="both" className="semio-graph-timeline-host h-full min-h-0 min-w-0 w-full overflow-auto overscroll-contain" role="region" aria-label={label} data-surface-id={node.surfaceId} {...trigger()}>
      <HistoryTable
        id={childElementId(windowInstanceId ?? node.surfaceId, "table")}
        columns={columns}
        onSelectCheckpoint={(checkpointId) =>
          onAction({
            controllerId: node.controllerId,
            action: "checkoutCheckpoint",
            args: { checkpointId },
          })
        }
      />
      <ContextMenuController {...controller} />
    </Scrollable>
  );
}
//#endregion GraphTimelineHost
//#endregion 🔖️GraphTimelineHost
