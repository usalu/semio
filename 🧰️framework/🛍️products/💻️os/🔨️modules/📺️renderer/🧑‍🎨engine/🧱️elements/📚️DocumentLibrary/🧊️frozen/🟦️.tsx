import * as React from "../../⚛️react-port/🟦️.ts";
import { useEditorCoverV1 } from "../../🚦️input-order/🪟️cover/🟦️.ts";
import { documentLibraryTextV1 } from "../🟦️.tsx";

/** 🧊️ While a document is handed over, or after it was taken by force, nothing of it takes input. */
export function FrozenDocumentV1({ locale, handover }: Readonly<{ locale: string; handover: "giving" | "lost" }>): React.ReactElement {
  const cover = React.useRef<HTMLDivElement | null>(null);
  useEditorCoverV1(cover, true);
  return <div ref={cover} tabIndex={-1} data-editor-cover="" role="alert" className="absolute inset-0 z-40 flex items-center justify-center bg-background/80 px-double">{documentLibraryTextV1(locale, handover === "giving" ? "handingOver" : "lost")}</div>;
}
