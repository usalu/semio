import * as React from "react";
import { useLabel } from "../../🏷️Label/🟦️.tsx";

/** 🚑️ What a part that threw while rendering shows in its place: what happened, and a way to draw it again. */
function PaneFault({ message, onRetry }: { readonly message: string; readonly onRetry: () => void }) {
  const failed = useLabel("ui.common.renderError");
  const retry = useLabel("ui.common.retry");
  return (
    <div role="alert" data-slot="pane-fault" className="min-w-0 p-single text-xs">
      <p className="break-words">{`${failed}: ${message}`}</p>
      <button type="button" className="mt-single cursor-pointer border px-single" onClick={onRetry}>
        {retry}
      </button>
    </div>
  );
}

/** 🧱️ Keeps a render error inside one pane or panel, so the rest of the screen stays usable. */
export class PaneFaultBoundary extends React.Component<{ readonly children?: React.ReactNode }, { readonly message: string | null }> {
  override state: { readonly message: string | null } = { message: null };
  static getDerivedStateFromError(error: unknown): { readonly message: string } {
    return { message: error instanceof Error ? error.message : String(error) };
  }
  private readonly retry = () => this.setState({ message: null });
  override render(): React.ReactNode {
    return this.state.message === null ? this.props.children : <PaneFault message={this.state.message} onRetry={this.retry} />;
  }
}
