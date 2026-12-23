/** 💬️ The live readout of a running gumball drag, visible at the top of the pane and announced politely. */
import { useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { createWorldGumballReadoutStore, worldGumballReadoutV1 } from "../🟦️.ts";

export function WorldGumballReadoutLine({ store, locale }: { readonly store: ReturnType<typeof createWorldGumballReadoutStore>; readonly locale: string }) {
  const state = useSyncExternalStore(store.subscribe, store.get, store.get);
  const text = state && worldGumballReadoutV1(state.lock, state.motion, state.frame, locale);
  return <span role="status" aria-live="polite" data-slot="gumball-readout" className={text ? "pointer-events-none absolute left-1/2 top-2 z-50 -translate-x-1/2 bg-background/90 px-2 py-1 text-sm tabular-nums text-foreground" : "sr-only"}>{text}</span>;
}
