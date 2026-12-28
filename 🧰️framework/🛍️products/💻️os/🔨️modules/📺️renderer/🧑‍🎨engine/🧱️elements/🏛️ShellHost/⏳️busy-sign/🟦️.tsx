/** ⏳️ The busy sign over the canvas; it takes no input. */
import { SharedBorderRow } from "@semio-tech/ui-react";
import * as React from "../../⚛️react-port/🟦️.ts";
import { busySignTextV1, busySignV1 } from "./🟦️.ts";

export function BusySignV1({ locale }: Readonly<{ locale: string }>): React.ReactElement | null {
  const shown = React.useSyncExternalStore(busySignV1.subscribe, busySignV1.shown, busySignV1.shown);
  return shown ? <SharedBorderRow role="status" aria-live="polite" data-semio-busy="" className="pointer-events-none absolute left-1/2 top-1/2 z-30 -translate-x-1/2 -translate-y-1/2 max-w-full bg-background text-center [overflow-wrap:anywhere] px-double py-single text-sm">{busySignTextV1(locale)}</SharedBorderRow> : null;
}
