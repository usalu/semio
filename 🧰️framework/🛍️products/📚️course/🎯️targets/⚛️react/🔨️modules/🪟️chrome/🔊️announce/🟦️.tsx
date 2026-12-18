/** 🔊️ The polite live region that announces what an action changed, and the hook that feeds it.
 *
 * @see https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html — status messages
 */

import { useCallback, useEffect, useRef, useState, type ReactElement } from "react";

/** 🔈️ What a polite live region says: the message and how many were said before it, so a repeated message is a new one. */
export interface Announcement {
  readonly message: string;
  readonly serial: number;
}

/** 🗨️ The message of a polite live region, and the function that replaces it — after `delayMs` without a newer one, so
 * a burst of changes is announced once, by its last message. */
export function useAnnouncement(delayMs = 0): { readonly announcement: Announcement; readonly announce: (message: string) => void } {
  const [announcement, setAnnouncement] = useState<Announcement>({ message: "", serial: 0 });
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const announce = useCallback(
    (message: string) => {
      const say = (): void => setAnnouncement((said) => ({ message, serial: said.serial + 1 }));
      clearTimeout(timer.current);
      if (delayMs <= 0) say();
      else timer.current = setTimeout(say, delayMs);
    },
    [delayMs],
  );
  return { announcement, announce };
}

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
