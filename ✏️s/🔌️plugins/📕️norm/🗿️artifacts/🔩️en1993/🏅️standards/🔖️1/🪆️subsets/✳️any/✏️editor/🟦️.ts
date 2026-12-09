/** ✏️ EN1993 editor dialect and mode identifiers. */
export const EN1993_EDITOR_DIALECT = { artifactKind: "s.norm-eurocode-structural.en1993", standard: "1", subset: "*" } as const;

export const EN1993_MODE_IDS = ["members", "connections", "stability"] as const;

export const EN1993_SIGNATURE_WINDOW_IDS = ["norm-en1993-profile", "norm-en1993-buckling", "norm-en1993-connection"] as const;
