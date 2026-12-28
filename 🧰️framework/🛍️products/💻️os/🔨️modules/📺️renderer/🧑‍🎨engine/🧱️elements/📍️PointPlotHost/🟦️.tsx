/** 📍️ The React host of the `semio.ui.point-plot@1` extension: a drag previews through the node's press lane and commits
 * once; every editing key commits once. */

import { PointPlot, parsePointPlotProps } from "@semio-tech/ui-react";
import type { UiValue } from "@semio-tech/framework";
import type { ReactElement } from "../⚛️react-port/🟦️.ts";
import type { ExtensionHostPropsV1 } from "../🗣️Interpreter/🧩️host-contract/🟦️.ts";
import { shellLabel } from "../🛠️ShellHelpers/🏷️labels/🟦️.tsx";

export function PointPlotHost({ value, nodeId, nodeKey, press }: ExtensionHostPropsV1): ReactElement {
  const props = parsePointPlotProps(value);
  if (!props) return <p role="alert">{shellLabel("ui.common.extensionUnavailable")}</p>;
  return (
    <div data-ui-node-id={nodeId} data-ui-node-key={nodeKey} className="w-full min-w-0">
      <PointPlot
        id={`ui-point-plot-${nodeId}`}
        points={props.points}
        spec={props}
        labels={props.labels}
        height={props.hostContentHeight}
        disabled={props.disabled || !press}
        onDrag={(points) => press?.offer(points as unknown as UiValue)}
        onCommit={(points) => press?.commitExact(points as unknown as UiValue)}
        onCancel={() => press?.abort("blur")}
      />
    </div>
  );
}
