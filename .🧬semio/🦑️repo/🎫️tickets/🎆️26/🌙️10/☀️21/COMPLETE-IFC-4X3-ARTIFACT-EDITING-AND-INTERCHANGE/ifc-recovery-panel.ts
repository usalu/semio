import type { RecoveryRef, RecoverySeed, RecoveryState } from "./ifc-recovery-recorder.ts";

export type RecoveryCursor = Readonly<{ updatedAtMs: number; sessionId: string }>;
export type RecoveryEntry = Readonly<{
  ref: RecoveryRef;
  head: number;
  filename: string;
  edition: RecoverySeed["edition"];
  createdAtMs: number;
  updatedAtMs: number;
}>;
interface RecoveryPanelPort {
  list(cursor: RecoveryCursor | null, limit: number, signal: AbortSignal): Promise<{ entries: readonly RecoveryEntry[]; next: RecoveryCursor | null }>;
  restore(entry: RecoveryEntry, origin: HTMLElement): void;
  discard(entry: RecoveryEntry, signal: AbortSignal): Promise<void>;
  retry(): void;
  activeSession(): string | undefined;
}
const wording = {
  en: {
    recover: "Recover unsaved edits", title: "Recover unsaved IFC edits", entries: "Recovered models",
    previous: "Previous models", next: "Next models", open: "Open recovered model", close: "Close",
    discard: "Discard recovery", keep: "Keep recovery", confirm: "Discard",
    ask: "Discard this recovery? The captured unsaved edits will be removed.",
    loading: "Loading local recoveries…", empty: "No unsaved IFC recoveries",
    unavailable: "Local recoveries could not be read", conflict: "Recovery changed. Refresh and try again.",
    refresh: "Refresh recoveries", pending: "Saving recovery…", saved: "Local recovery available",
    failed: "Local recovery could not be saved", limited: "Local recovery history limit reached",
    retry: "Retry recovery", restored: "Unsaved edits recovered",
    captureFailed: "This change could not be captured for recovery",
    restoreChanged: "Recovery changed. Choose it again to open the latest edits.",
    restoreFailed: "The recovered model could not be read",
  },
  de: {
    recover: "Ungespeicherte Änderungen wiederherstellen", title: "Ungespeicherte IFC-Änderungen wiederherstellen", entries: "Modelle zur Wiederherstellung",
    previous: "Vorherige Modelle", next: "Weitere Modelle", open: "Wiederhergestelltes Modell öffnen", close: "Schließen",
    discard: "Wiederherstellung verwerfen", keep: "Wiederherstellung behalten", confirm: "Verwerfen",
    ask: "Diese Wiederherstellung verwerfen? Die erfassten ungespeicherten Änderungen werden entfernt.",
    loading: "Lokale Wiederherstellungen werden geladen…", empty: "Keine ungespeicherten IFC-Wiederherstellungen",
    unavailable: "Lokale Wiederherstellungen konnten nicht gelesen werden", conflict: "Die Wiederherstellung wurde geändert. Aktualisieren und erneut versuchen.",
    refresh: "Wiederherstellungen aktualisieren", pending: "Wiederherstellung wird gespeichert…", saved: "Lokale Wiederherstellung verfügbar",
    failed: "Lokale Wiederherstellung konnte nicht gespeichert werden", limited: "Verlaufslimit der lokalen Wiederherstellung erreicht",
    retry: "Wiederherstellung erneut speichern", restored: "Ungespeicherte Änderungen wiederhergestellt",
    captureFailed: "Diese Änderung konnte nicht zur Wiederherstellung erfasst werden",
    restoreChanged: "Die Wiederherstellung wurde geändert. Erneut wählen, um die neuesten Änderungen zu öffnen.",
    restoreFailed: "Das wiederhergestellte Modell konnte nicht gelesen werden",
  },
} as const;
type RecoveryLocale = keyof typeof wording;
type PageStatus = "loading" | "empty" | "unavailable" | "conflict";
function button(id: string): HTMLButtonElement {
  const button = document.createElement("button");
  button.id = id;
  button.type = "button";
  return button;
}

/** 🛟 Recover locally committed IFC edits without writing to named draft history. */
export function createRecoveryPanel(anchor: HTMLElement, statusAnchor: HTMLElement, port: RecoveryPanelPort) {
  const launch = button("recovery-open");
  const retry = button("recovery-retry");
  const status = document.createElement("span");
  status.id = "recovery-status";
  status.setAttribute("role", "status");
  status.style.gridColumn = "1 / -1";
  const dialog = document.createElement("dialog");
  dialog.id = "recovery-chooser";
  dialog.setAttribute("aria-labelledby", "recovery-title");
  dialog.style.cssText = "box-sizing:border-box;width:min(36rem,calc(100vw - 2rem));max-height:calc(100dvh - 2rem);overflow:auto";
  const title = document.createElement("h2");
  title.id = "recovery-title";
  const listLabel = document.createElement("label");
  listLabel.htmlFor = "recovery-list";
  const list = document.createElement("select");
  list.id = "recovery-list";
  list.size = 6;
  list.style.cssText = "display:block;width:100%;min-width:0";
  const pageStatus = document.createElement("p");
  pageStatus.id = "recovery-chooser-status";
  pageStatus.setAttribute("role", "status");
  const previous = button("recovery-previous");
  const next = button("recovery-next");
  const refresh = button("recovery-refresh");
  const restore = button("recovery-restore");
  const discard = button("recovery-discard");
  const close = button("recovery-close");
  const confirmGroup = document.createElement("div");
  const question = document.createElement("p");
  const keep = button("recovery-keep");
  const confirm = button("recovery-confirm");
  confirmGroup.append(question, keep, confirm);
  dialog.append(title, pageStatus, listLabel, list, previous, next, refresh, restore, discard, close, confirmGroup);
  anchor.after(launch);
  statusAnchor.after(status, retry);
  document.body.append(dialog);

  let locale: RecoveryLocale | undefined;
  type Status = RecoveryState | "restored" | "restoreChanged" | "restoreFailed";
  let active: Status | undefined;
  let message: PageStatus | undefined;
  let request: AbortController | undefined;
  let rows: readonly RecoveryEntry[] = [];
  let cursors: (RecoveryCursor | null)[] = [null];
  let further: RecoveryCursor | null = null;
  let target: RecoveryEntry | undefined;
  let locked = true;
  const selected = () => rows.find(entry => entry.ref.sessionId === list.value);

  function render(): void {
    launch.hidden = !locale;
    launch.disabled = locked;
    retry.hidden = active !== "failed" || !locale;
    status.hidden = !active || !locale;
    retry.disabled = locked;
    confirmGroup.hidden = !target;
    const fetching = Boolean(request);
    list.disabled = fetching || !!target || !rows.length;
    previous.disabled = fetching || !!target || cursors.length < 2;
    next.disabled = fetching || !!target || !further;
    restore.disabled = fetching || !!target || !selected();
    discard.disabled = restore.disabled;
    refresh.hidden = message !== "conflict" && message !== "unavailable";
    if (!locale) return;
    const text = wording[locale];
    status.textContent = active ? text[active] : "";
    pageStatus.textContent = message ? text[message] : "";
    for (const [element, label] of [
      [launch, text.recover], [retry, text.retry], [title, text.title], [listLabel, text.entries],
      [previous, text.previous], [next, text.next], [refresh, text.refresh], [restore, text.open],
      [discard, text.discard], [close, text.close], [question, text.ask], [keep, text.keep], [confirm, text.confirm],
    ] as const) element.textContent = label;
  }

  function options(): void {
    const value = list.value;
    list.replaceChildren();
    if (!locale) return;
    const date = new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "medium" });
    for (const row of rows) {
      list.append(new Option(`${row.filename} · ${row.edition} · #${row.head} · ${date.format(row.updatedAtMs)}`, row.ref.sessionId));
    }
    list.value = value;
  }

  function begin(): AbortController {
    request?.abort();
    request = new AbortController();
    return request;
  }

  async function load(stack: (RecoveryCursor | null)[]): Promise<void> {
    const controller = begin();
    message = "loading";
    render();
    try {
      const result = await port.list(stack.at(-1) ?? null, 12, controller.signal);
      if (request !== controller || !dialog.open) return;
      rows = result.entries.filter(entry => entry.ref.sessionId !== port.activeSession());
      further = result.next;
      cursors = stack;
      message = rows.length || further || stack.length > 1 ? undefined : "empty";
      options();
    } catch {
      if (request === controller && dialog.open) message = "unavailable";
    } finally {
      if (request === controller) { request = undefined; render(); }
    }
  }

  async function remove(entry: RecoveryEntry): Promise<void> {
    target = undefined;
    const controller = begin();
    message = "loading";
    render();
    try {
      await port.discard(entry, controller.signal);
      if (request === controller && dialog.open) {
        request = undefined;
        await load(cursors);
        if (dialog.open) (list.disabled ? close : list).focus();
      }
    } catch {
      if (request === controller && dialog.open) {
        message = "conflict";
        refresh.hidden = false;
        refresh.focus();
      }
    } finally {
      if (request === controller) { request = undefined; render(); }
    }
  }

  launch.onclick = () => {
    if (!locale || locked || dialog.open) return;
    rows = [];
    cursors = [null];
    further = null;
    target = undefined;
    options();
    dialog.showModal();
    close.focus();
    void load(cursors);
  };
  retry.onclick = () => port.retry();
  close.onclick = () => dialog.close();
  dialog.addEventListener("close", () => {
    if (dialog.open) return;
    request?.abort();
    request = undefined;
    target = undefined;
    if (!document.querySelector("dialog[open]")) launch.focus();
  });
  list.onchange = render;
  previous.onclick = () => { if (cursors.length > 1) void load(cursors.slice(0, -1)); };
  next.onclick = () => { if (further) void load([...cursors, further]); };
  refresh.onclick = () => { void load([null]); };
  restore.onclick = () => {
    const entry = selected();
    if (!entry || target || request) return;
    dialog.close();
    port.restore(entry, launch);
  };
  discard.onclick = () => {
    const entry = selected();
    if (!entry || request) return;
    target = entry;
    render();
    keep.focus();
  };
  keep.onclick = () => {
    target = undefined;
    render();
    discard.focus();
  };
  confirm.onclick = () => { if (target && !request) void remove(target); };

  render();
  return {
    isOpen: () => dialog.open,
    setLocked(value: boolean) { locked = value; render(); },
    setLocale(value: RecoveryLocale) { locale = value; options(); render(); },
    showState(value?: Status) { active = value; render(); },
  };
}
