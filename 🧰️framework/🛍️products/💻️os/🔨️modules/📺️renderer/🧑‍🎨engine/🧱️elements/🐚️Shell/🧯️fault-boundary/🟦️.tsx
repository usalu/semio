/** 🧯️ Scoped React fault boundary of the shell: logs the fault and renders a localized fallback with optional retry. Leaf module below the shell composition root, so hosts can import it without importing the root. */
import * as React from "../../⚛️react-port/🟦️.ts";
import { Component, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { Button, type UiLabel } from "@semio-tech/ui-react";
import { SemioFaultError, type Fault } from "@semio-tech/framework";
import { shellLabel } from "../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { GPU_UNAVAILABLE_FAULT_CODE, gpuFailureOfV1, gpuUnavailableTextV1 } from "../../🛠️ShellHelpers/🏷️labels/🎮️gpu-unavailable/🟦️.ts";

//#region ErrorBoundary
/** 🎮️ What stands where a view cannot be drawn: that there is no graphics device, what to do about it, and the raw failure for a report. */
export function GpuUnavailableNotice({ fault, boundaryId, onRetry }: { readonly fault: Fault; readonly boundaryId?: string; readonly onRetry?: () => void }): React.ReactElement {
  const { title, advice } = gpuUnavailableTextV1(typeof document === "undefined" ? "" : document.documentElement.lang.split("-")[0]!);
  return (
    <div className="p-double" role="alert" data-fault-code={GPU_UNAVAILABLE_FAULT_CODE} data-shell-fault-boundary={boundaryId}>
      <p className="text-sm font-medium text-destructive">{title}</p>
      <p className="mt-single text-sm text-foreground">{advice}</p>
      <details className="mt-single text-xs text-muted-foreground"><summary>Details</summary><p className="break-words">{fault.message}</p></details>
      {onRetry ? <Button className="mt-single" icon="rotate-ccw" text={shellLabel("ui.common.retry")} onClick={onRetry} /> : null}
    </div>
  );
}

/** 🧯️ A scoped, accessible shell fault with an optional retry action. */
export function ShellFaultNotice({ boundaryId, fallbackLabel, message, onRetry }: { readonly boundaryId: string; readonly fallbackLabel: UiLabel; readonly message: string; readonly onRetry?: () => void }): React.ReactElement {
  return (
    <div className="p-double" role="alert" data-shell-fault-boundary={boundaryId}>
      <p className="text-sm text-destructive">{fallbackLabel}</p>
      <details className="mt-single text-xs text-muted-foreground"><summary>Details</summary><p className="break-words">{message}</p></details>
      {onRetry ? <Button className="mt-single" icon="rotate-ccw" text={shellLabel("ui.common.retry")} onClick={onRetry} /> : null}
    </div>
  );
}

type ShellFaultBoundaryProps = {
  readonly boundaryId: string;
  readonly fallbackLabel: UiLabel;
  readonly children: ReactNode;
  readonly onFault?: (fault: Fault | null, error: Error, boundaryId: string) => void;
  readonly retry?: () => void;
};

type ShellFaultBoundaryState = { readonly hasFault: boolean; readonly message: string; readonly fault: Fault | null };

/** 🧯️ Scoped React fault boundary — logs `[TRACE] shell fault` and renders a localized fallback with optional retry. */
export class ShellFaultBoundary extends Component<ShellFaultBoundaryProps, ShellFaultBoundaryState> {
  constructor(props: ShellFaultBoundaryProps) {
    super(props);
    this.state = { hasFault: false, message: "", fault: null };
  }

  static getDerivedStateFromError(error: Error): ShellFaultBoundaryState {
    const fault = gpuFailureOfV1(error) ?? (error instanceof SemioFaultError ? error.fault : null);
    return { hasFault: true, message: fault?.message ?? error.message, fault };
  }

  componentDidCatch(error: Error, info: React.ErrorInfo) {
    this.props.onFault?.(error instanceof SemioFaultError ? error.fault : null, error, this.props.boundaryId);
  }

  private readonly retry = () => {
    this.setState({ hasFault: false, message: "", fault: null });
    this.props.retry?.();
  };

  render() {
    if (this.state.hasFault) {
      if (this.state.fault?.code === GPU_UNAVAILABLE_FAULT_CODE) return <GpuUnavailableNotice fault={this.state.fault} boundaryId={this.props.boundaryId} onRetry={this.props.retry ? this.retry : undefined} />;
      return <ShellFaultNotice boundaryId={this.props.boundaryId} fallbackLabel={this.props.fallbackLabel} message={this.state.message} onRetry={this.retry} />;
    }
    return this.props.children;
  }
}
//#endregion ErrorBoundary
