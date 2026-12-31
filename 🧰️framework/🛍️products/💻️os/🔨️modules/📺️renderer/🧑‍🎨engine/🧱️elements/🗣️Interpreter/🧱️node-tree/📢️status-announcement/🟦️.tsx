import * as React from "../../../⚛️react-port/🟦️.ts";
import { resolveTranslationLabel } from "@semio-tech/ui-react";

/** 📢️ A visually hidden polite live region announcing a surface's loading or empty state, so the otherwise silent wait reaches assistive technology. */
export function TreeStatusAnnouncement(props: Readonly<{ text: unknown; busy: boolean }>): React.ReactElement {
  return (
    <span role="status" aria-live="polite" aria-busy={props.busy} className="sr-only">
      {resolveTranslationLabel(props.text)}
    </span>
  );
}
