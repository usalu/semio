import { useEffect } from "react";

/** 🛡️ Keeps the site's waiting-update notice aligned with durable document state. */
export function useHeldUpdateV1(blocked: boolean, failure: unknown): void {
  useEffect(() => {
    const publish = (held: boolean, failed: boolean): void => { window.dispatchEvent(new CustomEvent("semio:update-protection", { detail: { blocked: held, failed } })); };
    publish(blocked, failure !== undefined);
    return () => publish(true, false);
  }, [blocked, failure]);
}
