/** ▶️ Forms viewer — preview window: typed twin of `🦀️.rs`'s boundary. The window shows one screen of the form at a time; its only state
 * is the configured `viewerScreen`/`viewerPage` position (see `🚶️walkthrough/🟦️.ts`), never an answer. */

/** ▶️ The Try window's typed view-model — mirrors the Rust `render()` boundary's sole input. */
export interface FormsViewTryViewModel {
  windowKindId: "forms-view-try";
  bodyKey: "forms.view.try";
}

export const FORMS_VIEW_TRY_WINDOW_KIND_ID = "forms-view-try" as const;
export const FORMS_VIEW_TRY_BODY_KEY = "forms.view.try" as const;
