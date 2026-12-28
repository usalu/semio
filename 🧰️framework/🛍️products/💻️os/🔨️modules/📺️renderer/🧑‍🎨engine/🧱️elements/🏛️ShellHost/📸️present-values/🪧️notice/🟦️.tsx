/** 🪧️ What a command form says while the document's values are on their way, and the open offer of the declared values when they do not come. */
import { useLayoutEffect, type ReactElement } from "react";
import { Button, Icon, useShellScope } from "@semio-tech/ui-react";
import { presentValueFormsV1, type PresentValueFormKindV1, type PresentValueRequestV1 } from "../🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
import { shellLabelLocale } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";

const TEXTS = {
  pending: { en: "Reading the document's values…", de: "Werte des Dokuments werden gelesen…" },
  unanswered: { en: "The document's values did not arrive. The fields show the declared values.", de: "Die Werte des Dokuments sind nicht angekommen. Die Felder zeigen die vorgegebenen Werte." },
  declare: { en: "Use the declared values", de: "Vorgegebene Werte verwenden" },
} as const;

export const presentValuesTextV1 = (text: keyof typeof TEXTS): string => localizedLabelTextV1(TEXTS[text], shellLabelLocale());

/** 📡️ Tells the shell that a form is on screen, for as long as it is. */
export function PresentValuesProbeV1({ kind, formKey, action, windowId }: { readonly windowId?: string; readonly kind: PresentValueFormKindV1; readonly formKey: string; readonly action: string }): null {
  const scope = useShellScope();
  useLayoutEffect(() => presentValueFormsV1(scope).show(kind, formKey, action, windowId), [scope, kind, formKey, action, windowId]);
  return null;
}

export function PresentValuesNoticeV1({ request }: { readonly request: PresentValueRequestV1 }): ReactElement {
  const scope = useShellScope();
  if (request.state === "pending") return <p role="status" aria-busy="true">{presentValuesTextV1("pending")}</p>;
  return (
    <div role="alert">
      <p>{presentValuesTextV1("unanswered")}</p>
      <Button type="button" variant="outline" icon={<Icon icon="check" size="small" />} text={presentValuesTextV1("declare")} onClick={() => presentValueFormsV1(scope).declare(request)} />
    </div>
  );
}
