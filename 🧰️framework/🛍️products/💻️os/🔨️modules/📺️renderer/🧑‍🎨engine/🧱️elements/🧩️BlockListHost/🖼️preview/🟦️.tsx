/** 🖼️ The non-interactive picture of what one block asks for. Child module of {@link ../🟦️.tsx | BlockListHost}. */
import * as React from "../../⚛️react-port/🟦️.ts";
import type { BlockListPreview } from "@semio-tech/framework";
import { Icon } from "@semio-tech/ui-react";

const SHOWN_OPTIONS = 5;
const FIELD = "flex h-5 min-w-0 items-center bg-muted/50 px-1";

/** 📏️ The height a preview takes before it has been measured. */
export function blockListPreviewHeightV1(preview: BlockListPreview | undefined): number {
  if (!preview) return 0;
  if (preview.control === "choice" || preview.control === "choices") return 20 * Math.min(SHOWN_OPTIONS + 1, Math.max(1, preview.options?.length ?? 1));
  if (preview.control === "paragraph" || preview.control === "signature" || preview.control === "grid") return 48;
  return preview.control === "media" ? 64 : 24;
}

function marks(preview: BlockListPreview): React.ReactNode {
  const options = preview.options ?? [];
  const more = options.length > SHOWN_OPTIONS ? <span>+{options.length - SHOWN_OPTIONS}</span> : null;
  const hint = <span className="min-w-0 flex-1 truncate">{preview.placeholder}</span>;
  switch (preview.control) {
    case "choice":
    case "choices":
      return <span className="flex flex-col">{options.slice(0, SHOWN_OPTIONS).map((option, index) => <span key={index} className="flex h-5 min-w-0 items-center"><Icon icon={preview.control === "choice" ? "circle" : "square"} size="small" /><span className="truncate">{option}</span></span>)}{more}</span>;
    case "scale":
      return <span className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,1.75rem),1fr))]">{options.slice(0, 11).map((option, index) => <span key={index} className={`${FIELD} justify-center`}><span className="truncate">{option}</span></span>)}</span>;
    case "menu":
      return <span className={FIELD}><span className="min-w-0 flex-1 truncate">{preview.placeholder ?? options[0]}</span><Icon icon="chevron-down" size="small" /></span>;
    case "paragraph":
      return <span className={`${FIELD} h-12 items-start`}>{hint}</span>;
    case "toggle":
      return <Icon icon="square" size="small" />;
    case "slider":
      return <span className="flex h-5 items-center"><span className="h-1 flex-1 bg-muted" /></span>;
    case "grid":
      return <span className="flex min-w-0 flex-col">{options.slice(0, SHOWN_OPTIONS).map((option, index) => <span key={index} className={FIELD}><span className="truncate">{option}</span></span>)}{more}</span>;
    case "media":
      return <span className={`${FIELD} h-16 justify-center`}><Icon icon="image" size="small" />{hint}</span>;
    case "signature":
      return <span className={`${FIELD} h-12 items-end`}><Icon icon="pencil" size="small" />{hint}</span>;
    default: {
      const icon = preview.control === "date" ? "calendar" : preview.control === "time" ? "clock" : preview.control === "color" ? "palette" : preview.control === "file" ? "file" : null;
      return <span className={FIELD}>{preview.control === "number" ? <span>123</span> : null}{icon ? <Icon icon={icon} size="small" /> : null}{hint}</span>;
    }
  }
}

/** 🖼️ Draws one preview; it is decoration and never takes focus. */
export function BlockPreview({ preview }: { readonly preview: BlockListPreview }) {
  return <span aria-hidden="true" data-bl-preview={preview.control} className="block text-xs text-muted-foreground">{marks(preview)}</span>;
}
