import * as React from "../../../⚛️react-port/🟦️.ts";

export function useStoredBackupNoticeV1() {
  const [notice, setNotice] = React.useState<"noPrevious" | "unreadableStored" | "savedWithoutImages">();
  const [saving, setSaving] = React.useState(false);
  const running = React.useRef(false);
  const save = async (work: () => Promise<boolean>) => {
    if (running.current) return;
    running.current = true;
    setSaving(true);
    try { setNotice(await work() ? undefined : "savedWithoutImages"); }
    finally { running.current = false; setSaving(false); }
  };
  return { notice, setNotice, save, saving };
}

export function StoredRecoveryScopeV1({ id, children }: Readonly<{ id: string; children: React.ReactNode }>): React.ReactElement {
  return <React.Fragment key={id}>{children}</React.Fragment>;
}
