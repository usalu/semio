/** 🌊️ The air flow of one placement on a 2D stage of the playgrounds (the section and the floor plan): one {@link FlowStage} laid over the whole stage, with the projection of {@link placedProjection}, so the flow stands where the figure stands, turns with its yaw and flips with it, and follows the shared clock.
 *
 * The flow of a placement is solved for its resting state (`restQuery`: its pose, its clip at the first instant) under the air the page holds; the figure beside it follows its own track on the timeline, the flow follows the clock (a placement whose track starts late or runs at another speed keeps the flow of the clock's phase).
 *
 * @see ../../🌊️flow/🖥️stage/🟦️.ts — the layer and the projection
 * @see ../../📍️placed/🟦️.tsx — the figure the flow belongs to
 */
import { useEffect, useRef, type ReactElement } from "react";
import { mmPerMetre } from "@teaching/staffage";
import type { Asset, Language, PlanarViewpoint } from "@teaching/staffage";
import type { StaffageClock } from "../../⏱️clock/🧱️core/🟦️.ts";
import { flowsIn } from "../../🌊️flow/🟦️.ts";
import type { FigureAir } from "../../🌊️flow/🌬️air/🟦️.ts";
import { FlowStage, placedProjection, type FlowStageOptions } from "../../🌊️flow/🖥️stage/🟦️.ts";
import { evaluateState } from "../../🧮️pipeline/🟦️.ts";
import type { Placement, Playground } from "../../💾️persistence/🟦️.ts";
import { trackedQuery } from "../../📍️placed/🟦️.tsx";
import { restQuery } from "../🎞️timeline/🟦️.ts";

/** ⚙️ The props of {@link PlacedFlow}: the placement, where its ground point is on the stage, and the air. */
export type PlacedFlowProps = {
  readonly asset: Asset;
  readonly placement: Placement;
  readonly pg: Pick<Playground, "view" | "scale">;
  readonly viewpoint: PlanarViewpoint;
  readonly clock: StaffageClock;
  readonly timelineS: number;
  readonly pxPerMm: number;
  readonly xPx: number;
  readonly groundPx: number;
  readonly air: FigureAir;
  readonly theme: "light" | "dark";
  readonly language: Language;
};

/** 🌊️ The flow layer of one placement; nothing is mounted unless the view is the thermal view of an asset that moves air and a layer is on. */
export function PlacedFlow(props: PlacedFlowProps): ReactElement | null {
  const { asset, placement, pg, viewpoint, air } = props;
  const host = useRef<HTMLDivElement | null>(null);
  const stage = useRef<FlowStage | null>(null);
  const wanted = air.flow.length > 0 && flowsIn(asset, pg.view);
  const latest = useRef(props);
  latest.current = props;
  const options = (): FlowStageOptions => {
    const now = latest.current;
    return {
      asset: now.asset,
      query: restQuery(now.asset, now.placement.pick),
      environment: now.air.environment ?? now.asset.thermal.environment,
      conditions: now.air.flowConditions,
      detail: now.air.flowDetail,
      clock: now.clock,
      layers: now.air.flow,
      theme: now.theme,
      range: { mode: "auto" },
      scale: now.pg.scale,
      language: now.language,
      projection: () => {
        const p = latest.current;
        const query = trackedQuery({ asset: p.asset, selection: p.placement.pick, offsetS: p.placement.offsetS, track: { input: p.placement, timelineS: p.timelineS } }, p.clock.state.frame / p.clock.state.fps);
        const rootM = evaluateState(p.asset, query).bones[p.asset.rig.root]?.origin.x ?? 0;
        return placedProjection({ xPx: p.xPx, groundPx: p.groundPx, rootM, mmPerMetre: mmPerMetre({ denominator: p.pg.scale }), pxPerMm: p.pxPerMm, yawDeg: p.viewpoint === "plan" ? p.placement.yawDeg : 0, mirrored: p.placement.mirrored }, p.viewpoint);
      },
    };
  };
  useEffect(() => {
    if (!wanted || host.current === null) return;
    const mounted = new FlowStage(host.current, options());
    stage.current = mounted;
    return () => {
      mounted.dispose();
      stage.current = null;
    };
  }, [wanted, asset]);
  useEffect(() => stage.current?.update(options()));
  return wanted ? <div ref={host} aria-hidden="true" data-placed-flow={placement.id} className="pointer-events-none absolute inset-0" style={{ zIndex: 20_000 }} /> : null;
}
