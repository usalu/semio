/** 🔎️ Trinity Rewriting editor — Jack window: typed twin of the read-only text surface showing the readable form of the rule. */

export interface TrinityRewritingEditJackViewModel {
  windowKindId: "trinity-rewriting-edit-jack";
  bodyKey: "trinity.rewriting.edit.jack";
  surfaceId: "trinity.rewriting.edit.jack";
  query: string;
  tokensJson?: string;
  readOnly: true;
}

export const TRINITY_REWRITING_EDIT_JACK_WINDOW_KIND_ID = "trinity-rewriting-edit-jack" as const;
export const TRINITY_REWRITING_EDIT_JACK_BODY_KEY = "trinity.rewriting.edit.jack" as const;
export const TRINITY_REWRITING_EDIT_JACK_SURFACE_ID = "trinity.rewriting.edit.jack" as const;
