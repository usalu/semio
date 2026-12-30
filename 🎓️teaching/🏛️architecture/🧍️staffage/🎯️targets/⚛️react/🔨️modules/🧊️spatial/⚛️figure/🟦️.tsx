/** ⚛️ `ModelFigure`: the React face of the 3D view. It mounts a {@link ModelStage} on a host element, keeps it in step with its props and disposes it with the component; all behaviour, texts and accessibility are the stage's, so the React figure and the custom element are one implementation.
 *
 * The stage keeps an option until it is told otherwise, so every optional setting the props leave out is handed over as unset: a figure that goes back to the asset's own environment, or to the default conditions of the air flow, shows exactly that.
 * Fill the parent: the host takes the size its parent gives it (the stage's custom property `--staffage-model-min-height` is the floor).
 *
 * @see ../🖥️stage/🟦️.ts — the stage and its customisation properties
 */
import { useEffect, useRef, type ReactElement } from "react";
import type { Asset, DisplayRange, Environment, EvaluationQuery, FlowConditions, FlowField, FlowLayer, FlowMarkDetail, ForceQuantity, Language, StyleId, Styling, ThermalQuantity, View } from "@teaching/staffage";
import type { StaffageClock } from "../../⏱️clock/🧱️core/🟦️.ts";
import { ModelStage, type StageOptions, type StageState, type ViewportCapture } from "../🖥️stage/🟦️.ts";
import type { CameraPresetName } from "../🟦️.ts";

/** ⚙️ The props of {@link ModelFigure}. */
export type ModelFigureProps = {
  readonly asset: Asset;
  readonly lighting?: StageOptions["lighting"];
  readonly outlook?: StageOptions["outlook"];
  readonly query: EvaluationQuery;
  readonly clock?: StaffageClock | null;
  readonly view: View;
  readonly style: StyleId;
  readonly styling?: Styling;
  readonly scale: number;
  readonly language: Language;
  readonly preset: CameraPresetName;
  readonly onPreset?: (preset: CameraPresetName) => void;
  readonly onScale?: (scale: number) => void;
  readonly onView?: (view: View) => void;
  readonly onState?: (state: StageState) => void;
  readonly onFlow?: (flow: FlowField | null) => void;
  readonly onCapture?: (capture: ViewportCapture | null) => void;
  readonly flow?: readonly FlowLayer[];
  readonly flowConditions?: FlowConditions;
  readonly flowDetail?: FlowMarkDetail;
  readonly environment?: Environment;
  readonly thermalQuantity?: ThermalQuantity;
  readonly forceQuantity?: ForceQuantity;
  readonly range?: DisplayRange;
  readonly theme?: "light" | "dark";
  readonly background?: string | null;
  readonly toolbar?: boolean | "camera";
  readonly framed?: boolean;
  readonly reducedMotion?: boolean;
  readonly backend?: StageOptions["backend"];
  readonly settleMs?: number;
  readonly className?: string;
};

const UNSET = { outlook: undefined, styling: undefined, environment: undefined, thermalQuantity: undefined, forceQuantity: undefined, range: undefined, theme: undefined, flow: undefined, flowConditions: undefined, flowDetail: undefined } as unknown as Partial<StageOptions>;

const optionsOf = (props: ModelFigureProps, callbacks: Pick<StageOptions, "onPreset" | "onScale" | "onView" | "onState" | "onFlow" | "onCapture">): StageOptions => {
  const { className: _className, onPreset: _onPreset, onScale: _onScale, onView: _onView, onState: _onState, onFlow: _onFlow, onCapture: _onCapture, ...rest } = props;
  return { ...UNSET, ...rest, framed: rest.framed ?? false, ...callbacks };
};

/** 🧊️ The interactive 3D model of an asset. */
export function ModelFigure(props: ModelFigureProps): ReactElement {
  const host = useRef<HTMLDivElement | null>(null);
  const stage = useRef<ModelStage | null>(null);
  const latest = useRef(props);
  latest.current = props;
  const callbacks: Pick<StageOptions, "onPreset" | "onScale" | "onView" | "onState" | "onFlow" | "onCapture"> = { onPreset: (preset) => latest.current.onPreset?.(preset), onScale: (scale) => latest.current.onScale?.(scale), onView: (view) => latest.current.onView?.(view), onState: (state) => latest.current.onState?.(state), onFlow: (flow) => latest.current.onFlow?.(flow), onCapture: (capture) => latest.current.onCapture?.(capture) };
  useEffect(() => {
    if (host.current === null) return;
    const mounted = new ModelStage(host.current, optionsOf(latest.current, callbacks));
    stage.current = mounted;
    return () => {
      mounted.dispose();
      stage.current = null;
    };
  }, []);
  useEffect(() => stage.current?.update(optionsOf(props, callbacks)));
  return <div ref={host} className={props.className} data-model-figure="" data-asset={props.asset.id} style={{ inlineSize: "100%", blockSize: "100%", minBlockSize: 0 }} />;
}
