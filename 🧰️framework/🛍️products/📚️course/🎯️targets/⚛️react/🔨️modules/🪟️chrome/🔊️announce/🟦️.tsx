/** 🔊️ The polite live region that announces what an action changed, and the hook that feeds it.
 *
 * @see https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html — status messages
 */

import type { ReactElement } from "react";
import type { Announcement } from "../🔢️values/🟦️.ts";

/** 📢️ The visually hidden polite live region announcing what a keyboard or pointer action changed; every announcement
 * is a new node, so the same sentence said twice is spoken twice. */
export function LiveRegion(props: { readonly announcement: Announcement }): ReactElement {
  const { message, serial } = props.announcement;
  return (
    <p className="sr-only" role="status" aria-live="polite" aria-atomic="true">
      {message === "" ? null : <span key={serial}>{message}</span>}
    </p>
  );
}
