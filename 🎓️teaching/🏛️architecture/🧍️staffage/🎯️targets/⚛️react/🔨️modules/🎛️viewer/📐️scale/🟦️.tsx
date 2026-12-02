/** 📐️ A drawing scale shared by the asset inspector, comparison and playground. */
import { useState, type ReactElement } from "react";
import { SCALE_PRESETS } from "@teaching/staffage";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { NumberField, Segmented } from "../../🪟️chrome/🟦️.tsx";

export function DrawingScaleField({ scale, onChange, unavailable, inline }: {
  readonly scale: number;
  readonly onChange: (scale: number) => void;
  readonly unavailable?: ReadonlyMap<number, string> | undefined;
  readonly inline?: boolean;
}): ReactElement {
  const { t } = useArchive();
  const [editing, setEditing] = useState<number | null>(null);
  const custom = editing === scale || !SCALE_PRESETS.some((preset) => preset === scale);
  const choices = SCALE_PRESETS.map((preset) => {
    const reason = unavailable?.get(preset);
    return { value: preset, label: `1:${preset}`, ...(reason === undefined ? {} : { unavailable: reason }) };
  });
  return (
    <>
      <Segmented inline={inline === true} label={t("viewer.scale")} value={custom ? -1 : scale} options={[...choices, { value: -1, label: t("viewer.scaleCustom"), title: t("viewer.scaleCustomHelp") }]} onChange={(value) => {
        setEditing(value === -1 ? scale : null);
        if (value !== -1) onChange(value);
      }} />
      {custom ? <NumberField label={t("viewer.scaleDenominator")} unit={t("viewer.scaleUnit")} min={1} max={100000} value={scale} onChange={(value) => {
        if (value === null) return;
        setEditing(value);
        onChange(value);
      }} /> : null}
    </>
  );
}
