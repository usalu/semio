/** 🚨️ Watches the start of what it holds: a render error, a shell that reports one or never gets ready shows the start-failure message. */
import * as React from "react";
import { useUiEffect as useEffect, useUiState as useState } from "@semio-tech/ui-react/runtime";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import { normsStartState, showNormsStartFailure } from "./🟦️.ts";

class Boundary extends React.Component<{ readonly onError: () => void; readonly children: React.ReactNode }, { readonly broken: boolean }> {
  override state = { broken: false };
  static getDerivedStateFromError() { return { broken: true }; }
  override componentDidCatch() { this.props.onError(); }
  override render() { return this.state.broken ? null : this.props.children; }
}

export function NormsStartGuard({ awaitShell, children }: { readonly awaitShell: boolean; readonly children: React.ReactNode }) {
  const [host, setHost] = useState<HTMLDivElement | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    if (!host || !awaitShell) return;
    const began = performance.now();
    let timer: ReturnType<typeof setTimeout>;
    const stop = () => { observer.disconnect(); clearTimeout(timer); };
    const judge = () => {
      const state = normsStartState({ ready: host.querySelector("[data-shell-ready]") !== null, error: host.querySelector("[data-shell-error]") !== null, elapsedMs: performance.now() - began });
      if (state === "starting") {
        clearTimeout(timer);
        timer = setTimeout(judge, Math.max(1, schema.definitions.Policy.const.startLimitSeconds * 1000 - (performance.now() - began)));
        return;
      }
      setFailed(state === "failed");
      stop();
    };
    const observer = new MutationObserver(judge);
    observer.observe(host, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-shell-ready", "data-shell-error"] });
    judge();
    return stop;
  }, [host, awaitShell]);
  useEffect(() => {
    if (!host || !failed) return;
    const message = showNormsStartFailure(host, () => window.location.reload());
    return () => message.remove();
  }, [host, failed]);
  return (
    <div ref={setHost} className="relative size-full">
      <Boundary onError={() => setFailed(true)}>{children}</Boundary>
    </div>
  );
}
