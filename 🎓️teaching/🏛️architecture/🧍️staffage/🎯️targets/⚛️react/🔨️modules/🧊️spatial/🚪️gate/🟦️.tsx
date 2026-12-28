/** 🚪️ The gate to the 3D code: the viewer, the model pipeline and the exporters are separate chunks that load the first time something asks for them, so a page that only draws never downloads them. Everything else in the archive reaches the viewer through here and the exporters through a dynamic import in the downloads, never by a static import.
 *
 * `SpatialFigure` shows the interactive 3D model of one asset and `SpatialPlayground` the placed assets of the playground in one scene; while its code loads it says so in words, and if the code cannot be loaded it says that in the reader's language and offers to try again.
 *
 * @see ../⚛️figure/🟦️.tsx — what is loaded
 * @see ../../📤️downloads/🟦️.ts — loads the 3D exporter the same way
 */
import { Component, Suspense, lazy, type ComponentType, type ReactElement, type ReactNode } from "react";
import { translator } from "../../🌐️i18n/🟦️.ts";
import { requirePreloadRecovery } from "../../⚡️intent-preload/🟦️.ts";
import type { ModelFigureProps } from "../⚛️figure/🟦️.tsx";
import type { ModelPlaygroundProps } from "../../🧪️playground/🧊️model/🟦️.tsx";

function modelChunk<P>(read: () => Promise<{ default: ComponentType<P> }>) {
  let pending: ReturnType<typeof read> | undefined;
  const load = () => pending ??= read().catch((error: unknown) => { pending = undefined; throw error; });
  const loadRequired = () => load().catch((error: unknown) => { requirePreloadRecovery(error); throw error; });
  let view = lazy(loadRequired);
  return { load, view: () => view, retry: () => { view = lazy(loadRequired); } };
}

const playground = modelChunk<ModelPlaygroundProps>(() => import("../../🧪️playground/🧊️model/🟦️.tsx").then((module) => ({ default: module.ModelPlayground })));
const figure = modelChunk<ModelFigureProps>(() => import("../⚛️figure/🟦️.tsx").then((module) => ({ default: module.ModelFigure })));

/** 🪶️ Prepares the model module while leaving its WebGL context and scene on demand. */
export function warmModel(view: "figure" | "playground"): Promise<unknown> {
  return view === "playground" ? playground.load() : figure.load();
}

class Loading extends Component<{ readonly language: ModelFigureProps["language"]; readonly renderView: () => ReactNode; readonly retry: () => void }, { readonly failed: boolean; readonly attempt: number }> {
  override state = { failed: false, attempt: 0 };

  static getDerivedStateFromError(): { failed: true } {
    return { failed: true };
  }

  override render(): ReactNode {
    const t = translator(this.props.language);
    if (this.state.failed)
      return (
        <div role="alert" lang={this.props.language} data-model-state="error" style={{ padding: "0.5em", background: "color-mix(in srgb, currentColor 8%, transparent)" }}>
          <b>{t("model.error")}</b>{" "}
          <button type="button" data-shared-border-frame="" data-shared-border-edges="" style={{ border: 0, padding: "0.125em 0.625em", background: "color-mix(in srgb, currentColor 14%, transparent)", color: "inherit", font: "inherit", cursor: "pointer" }} onClick={() => { this.props.retry(); this.setState((previous) => ({ failed: false, attempt: previous.attempt + 1 })); }}>
            {t("model.retry")}
          </button>
        </div>
      );
    return <div key={this.state.attempt} style={{ inlineSize: "100%", blockSize: "100%" }}>{this.props.renderView()}</div>;
  }
}

/** 🧊️ The interactive 3D model, loaded on demand. */
export function SpatialFigure(props: ModelFigureProps): ReactElement {
  const t = translator(props.language);
  return (
    <Loading language={props.language} retry={figure.retry} renderView={() => {
      const ModelFigure = figure.view();
      return <Suspense fallback={<div role="status" lang={props.language} data-model-state="loading" style={{ padding: "0.5em" }}>{t("model.progress")}</div>}><ModelFigure {...props} /></Suspense>;
    }} />
  );
}

/** 🧪️ The 3D playground (every placed asset in one scene), loaded on demand like {@link SpatialFigure}. */
export function SpatialPlayground(props: ModelPlaygroundProps): ReactElement {
  const t = translator(props.language);
  return (
    <Loading language={props.language} retry={playground.retry} renderView={() => {
      const ModelPlayground = playground.view();
      return <Suspense fallback={<div role="status" lang={props.language} data-model-state="loading" style={{ padding: "0.5em" }}>{t("model.progress")}</div>}><ModelPlayground {...props} /></Suspense>;
    }} />
  );
}
