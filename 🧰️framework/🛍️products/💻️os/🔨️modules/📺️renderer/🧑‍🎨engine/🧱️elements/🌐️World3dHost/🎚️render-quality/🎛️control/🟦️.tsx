/** 🎛️ The window pane that chooses the render quality, the hook that resolves it and the frame-time sampler inside the canvas. */
import { surfaceControlProps } from "../../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts";
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { childElementId, SharedBorderRow, Pane, uiDataLabel, usePaneSlot, windowMeasuresBodyClass, type Anchor } from "@semio-tech/ui-react";
import type { StoragePort } from "@semio-tech/framework";
import { useFrame } from "../../🎨️mesh-render/🟦️.tsx";
import { readWorld3dQualityV1, subscribeWorld3dQualityV1, WORLD3D_QUALITY_LEVELS, world3dFrameMonitorV1, world3dFrameSampleV1, world3dQualityProfileV1, writeWorld3dQualityV1, type World3dQualityLevelV1, type World3dQualityTierV1 } from "../🟦️.ts";

const SETTLE_MS = 250;

const LABELS = {
  en: { title: "Render quality", current: "Current", levels: { auto: "Automatic", low: "Low", medium: "Medium", high: "High" } },
  de: { title: "Darstellungsqualität", current: "Aktuell", levels: { auto: "Automatisch", low: "Niedrig", medium: "Mittel", high: "Hoch" } },
} as const;

const labelsOf = (locale: string) => {
  const language = locale.toLowerCase().split(/[-_]/)[0];
  return language === "en" || language === "de" ? LABELS[language] : null;
};

/** 🎚️ The chosen level of this device and what it draws right now; the camera counts as moving until it has rested briefly, and only then does a new tier apply. */
export function useWorld3dRenderQualityV1(storage: StoragePort, navigating: boolean) {
  const level = useSyncExternalStore(subscribeWorld3dQualityV1, () => readWorld3dQualityV1(storage), () => readWorld3dQualityV1(storage));
  const [lingering, setLingering] = useState(navigating);
  const [tier, setTier] = useState<World3dQualityTierV1>("high");
  const [headroom, setHeadroom] = useState(false);
  const monitorRef = useRef(world3dFrameMonitorV1());
  useEffect(() => {
    if (navigating) return void setLingering(true);
    const timer = setTimeout(() => setLingering(false), SETTLE_MS);
    return () => clearTimeout(timer);
  }, [navigating]);
  const moving = navigating || lingering;
  useEffect(() => {
    if (moving) return;
    setTier(monitorRef.current.tier);
    setHeadroom(monitorRef.current.headroom);
  }, [moving]);
  const sample = useCallback((ms: number) => {
    monitorRef.current = world3dFrameSampleV1(monitorRef.current, ms);
  }, []);
  const setLevel = useCallback((next: World3dQualityLevelV1) => writeWorld3dQualityV1(storage, next), [storage]);
  return { level, setLevel, tier, moving, sample, profile: world3dQualityProfileV1(level, tier, moving, headroom) };
}

/** ⏱️ Measures the intervals of frames the canvas draws anyway while the camera moves; it never asks for one. */
export function World3dFrameSampler({ active, onSample }: { readonly active: boolean; readonly onSample: (ms: number) => void }) {
  const last = useRef(0);
  useFrame(() => {
    const now = performance.now();
    if (active && last.current) onSample(now - last.current);
    last.current = active ? now : 0;
  });
  return null;
}

export function World3dRenderQualityChoice({ id, level, tier, locale, onLevel }: {
  readonly id: string;
  readonly level: World3dQualityLevelV1;
  readonly tier: World3dQualityTierV1;
  readonly locale: string;
  readonly onLevel: (level: World3dQualityLevelV1) => void;
}) {
  const labels = labelsOf(locale);
  if (!labels) return null;
  return (
    <SharedBorderRow as="fieldset" {...surfaceControlProps} orientation="vertical" framed={false} className="pointer-events-auto m-0 min-w-0 border-0 p-0 text-xs" data-slot="world-render-quality">
      <legend className="sr-only">{labels.title}</legend>
      {WORLD3D_QUALITY_LEVELS.map((option) => (
        <label key={option} data-shared-border-cell="" className="flex min-h-6 cursor-pointer items-center px-single py-1 hover:bg-muted pointer-coarse:min-h-[44px]">
          <input className="me-single" type="radio" name={id} value={option} checked={level === option} onChange={() => onLevel(option)} />
          {labels.levels[option]}
        </label>
      ))}
      <span role="status" data-shared-border-cell="" className={level === "auto" ? "px-single py-1" : "sr-only"}>{level === "auto" ? `${labels.current}: ${labels.levels[tier]}` : ""}</span>
    </SharedBorderRow>
  );
}

export function World3dRenderQualityPane(props: { readonly windowElementSegment: string; readonly level: World3dQualityLevelV1; readonly tier: World3dQualityTierV1; readonly locale: string; readonly onLevel: (level: World3dQualityLevelV1) => void }) {
  const { windowElementSegment, ...choice } = props;
  const [anchor, setAnchor] = useState<Anchor>("bottom-right");
  const [folded, setFolded] = useState(true);
  const labels = labelsOf(choice.locale);
  const paneId = childElementId("framework.worldOrbit.renderQuality", windowElementSegment);
  const pane = labels ? (
    <Pane id={paneId} anchor={anchor} onAnchorChange={setAnchor} folded={folded} onFoldToggle={() => setFolded((value) => !value)} icon="sliders-horizontal" label={uiDataLabel(labels.title)} bodyClassName={windowMeasuresBodyClass} stackDataAttrs={{ "data-level": "pane" }} dimWhenOpen>
      <World3dRenderQualityChoice id={paneId} {...choice} />
    </Pane>
  ) : null;
  const portaled = usePaneSlot(pane);
  if (portaled) return portaled;
  return pane ? <div className="pointer-events-none absolute inset-0" data-slot="world-render-quality-fallback">{pane}</div> : null;
}
