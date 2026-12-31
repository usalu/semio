/** ⏳ Loads the optional Hub workspace only while its shell surface is open. */
import * as React from "../../../⚛️react-port/🟦️.ts";
import { useEffect, useState, type ComponentType } from "../../../⚛️react-port/🟦️.ts";
import { Button, useLabel } from "@semio-tech/ui-react";
import { hubUiLabel } from "../../🌐️ui-labels/🟦️.ts";
import type { HubWorkspaceProps } from "../🟦️.tsx";

type WorkspaceView = { kind: "loading" } | { kind: "failed" } | { kind: "ready"; Workspace: ComponentType<HubWorkspaceProps> };

/** 🏛️ Defers the Hub surface without delaying the shell or its other workspaces. */
export function DeferredHubWorkspaceV1(props: HubWorkspaceProps): React.ReactElement {
  const [view, setView] = useState<WorkspaceView>({ kind: "loading" });
  const [attempt, setAttempt] = useState(0);
  const loading = useLabel(hubUiLabel("os.hub.workspace.loading"));
  const failure = useLabel(hubUiLabel("os.hub.workspace.unavailable"));
  const retry = useLabel("ui.common.retry");
  const close = useLabel("ui.common.close");
  useEffect(() => {
    let current = true;
    void import("../🟦️.tsx").then(
      ({ HubWorkspace }) => { if (current) setView({ kind: "ready", Workspace: HubWorkspace }); },
      () => { if (current) setView({ kind: "failed" }); },
    );
    return () => { current = false; };
  }, [attempt]);
  if (view.kind === "ready") return <view.Workspace {...props} />;
  return (
    <div className="grid gap-single p-double">
      {view.kind === "loading" ? <p role="status">{loading}</p> : <p role="alert">{failure}</p>}
      <div className="flex justify-end gap-single">
        {view.kind === "failed" ? <Button type="button" icon="rotate-ccw" text={String(retry)} onClick={() => {
          setView({ kind: "loading" });
          setAttempt(previous => previous + 1);
        }} /> : null}
        <Button type="button" icon="x" text={String(close)} onClick={props.onClose} />
      </div>
    </div>
  );
}
