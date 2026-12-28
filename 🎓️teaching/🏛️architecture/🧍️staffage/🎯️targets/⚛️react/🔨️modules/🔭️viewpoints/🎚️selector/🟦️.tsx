/** 🎚️ The viewpoint selector: side elevation, front elevation, plan (top view) or three views, as one radio group with arrow-key selection and one polite live region that announces a change.
 *
 * Names come in the reader's language. A viewpoint the asset cannot draw at this scale stays selectable and is marked, with the reason from the resolver in its accessible name and tooltip, so choosing it shows why instead of silently choosing another.
 *
 * @see ../🟦️.ts — the choices, names and resolutions
 * @see ../🪟️sheet/🟦️.tsx — the three-view sheet that the "all" choice opens
 */
import type { ReactElement } from "react";
import type { Language, PlanarViewpoint } from "@teaching/staffage";
import { Segmented } from "../../🪟️chrome/🟦️.tsx";
import { SPATIAL_VIEWPOINTS, VIEWPOINT_CHOICES, VIEWPOINT_NAMES, VIEWPOINT_PHRASES, viewpointWord, type ViewResolution, type ViewpointChoice, type ViewpointKey } from "../🟦️.ts";

/** ⚙️ The props of {@link ViewpointSelector}. */
export type ViewpointSelectorProps = {
  readonly value: ViewpointChoice | null;
  readonly language: Language;
  readonly onChange: (choice: ViewpointChoice) => void;
  readonly focus?: PlanarViewpoint;
  readonly resolutions?: Readonly<Partial<Record<ViewpointKey, ViewResolution>>>;
  readonly names?: Readonly<Partial<Record<ViewpointKey, string>>>;
  readonly choices?: readonly ViewpointChoice[];
  readonly className?: string;
  readonly inline?: boolean;
};

/** 📢️ What a screen reader hears when the choice changes. */
export function announcement(value: ViewpointChoice, language: Language, focus: PlanarViewpoint = "elevation"): string {
  if (value === "model") return viewpointWord("viewpoints.announce.model", language);
  return value === "all" ? viewpointWord("viewpoints.announce.all", language, { view: VIEWPOINT_PHRASES[focus][language] }) : viewpointWord("viewpoints.announce.single", language, { view: VIEWPOINT_PHRASES[value][language] });
}

/** 🔭️ The selector. */
export function ViewpointSelector(props: ViewpointSelectorProps): ReactElement {
  const { value, language, onChange, resolutions, names, className, focus, inline, choices = VIEWPOINT_CHOICES } = props;
  return (
    <>
      <Segmented
        data={{ "data-viewpoint-selector": "" }}
        {...(className === undefined ? {} : { className })}
        {...(inline === undefined ? {} : { inline })}
        label={viewpointWord("viewpoints.label", language)}
        value={value}
        onChange={onChange}
        options={choices.map((choice) => {
          const resolution = choice === "all" ? undefined : resolutions?.[choice];
          const missing = resolution !== undefined && !resolution.available;
          const name = choice === "all" ? VIEWPOINT_NAMES.all[language] : names?.[choice] ?? VIEWPOINT_NAMES[choice][language];
          const reason = resolution !== undefined && !resolution.available ? resolution.message[language] : "";
          const spoken = missing ? viewpointWord("viewpoints.choice.unavailable", language, { name: VIEWPOINT_NAMES[choice][language], reason }) : VIEWPOINT_NAMES[choice][language];
          return { value: choice, label: missing ? <span className="line-through decoration-dotted">{name}</span> : name, name: spoken, title: missing ? spoken : viewpointWord((SPATIAL_VIEWPOINTS as readonly string[]).includes(choice) ? "viewpoints.helpSpatial" : "viewpoints.help", language), lang: language, ...(choice === "model" && !missing && { preloadKey: "model:figure" }) };
        })}
      />
      <span role="status" aria-live="polite" data-viewpoint-announcement="" className="sr-only">
        {value === null ? "" : announcement(value, language, focus)}
      </span>
    </>
  );
}
