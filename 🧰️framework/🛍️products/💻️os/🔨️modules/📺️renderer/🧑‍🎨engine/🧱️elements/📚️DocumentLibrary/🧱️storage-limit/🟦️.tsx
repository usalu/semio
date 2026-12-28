/** 🚧️ What a person is told once the open document can no longer be stored, and the ways to keep the work. */
import * as React from "../../⚛️react-port/🟦️.ts";
import { storageLimitTextV1, storageLimitV1 } from "./🟦️.ts";

/** 🪧️ The status cell and, once, the panel that explains it; leaving the page asks first from then on. */
export function StorageLimitNoticeV1({ locale, children }: Readonly<{ locale: string; children: React.ReactElement }>): React.ReactElement {
  const state = React.useSyncExternalStore(storageLimitV1.subscribe, storageLimitV1.snapshot, storageLimitV1.snapshot);
  const leaving = React.useRef((event: BeforeUnloadEvent) => { event.preventDefault(); event.returnValue = ""; });
  React.useEffect(() => {
    if (!state.reached) return;
    const ask = leaving.current;
    window.addEventListener("beforeunload", ask);
    return () => window.removeEventListener("beforeunload", ask);
  }, [state.reached]);
  if (!state.reached) return state.lost ? <>
    {children}
    <div role="alertdialog" aria-modal="false" data-semio-storage-lost="" className="fixed left-1/2 top-1/4 z-50 flex w-[min(32rem,90vw)] -translate-x-1/2 flex-col gap-single border bg-background p-double text-sm">
      <p>{storageLimitTextV1(locale, "lost")}</p>
      <div>
        <button type="button" className="px-single underline" data-semio-storage-limit-action="seen" onClick={() => void storageLimitV1.seen().catch((error: unknown) => console.error("[os-shell] the changes that could not be kept were not dropped", error))}>{storageLimitTextV1(locale, "understood")}</button>
      </div>
    </div>
  </> : children;
  const revert = (): void => {
    if (!window.confirm(storageLimitTextV1(locale, "revertAsk"))) return;
    window.removeEventListener("beforeunload", leaving.current);
    void storageLimitV1.forgetUnstored().catch((error: unknown) => console.error("[os-shell] the unsaved step could not be dropped", error)).then(() => window.location.reload());
  };
  const action = (label: string, run: () => void, name: string) => <button type="button" className="shrink-0 px-single underline" data-semio-storage-limit-action={name} onClick={run}>{label}</button>;
  return <>
    <div role="status" aria-live="polite" data-semio-save-state="beyond-limit" className="flex h-full min-w-0 items-center px-single text-xs text-destructive">{storageLimitTextV1(locale, "status")}</div>
    {state.explained ? null : <div role="alertdialog" aria-modal="false" data-semio-storage-limit="" className="fixed left-1/2 top-1/4 z-50 flex w-[min(32rem,90vw)] -translate-x-1/2 flex-col gap-single border bg-background p-double text-sm">
      <p>{storageLimitTextV1(locale, "explanation")}</p>
      <div className="flex flex-wrap gap-single">
        {action(storageLimitTextV1(locale, "exportSvg"), () => storageLimitV1.export("svg"), "svg")}
        {action(storageLimitTextV1(locale, "exportJson"), () => storageLimitV1.export("json"), "json")}
      </div>
      <div className="flex flex-wrap gap-single">
        {action(storageLimitTextV1(locale, "carryOn"), () => storageLimitV1.explained(), "carry-on")}
        {action(storageLimitTextV1(locale, "revert"), revert, "revert")}
      </div>
    </div>}
  </>;
}
