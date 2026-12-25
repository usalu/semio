exec(open("apply.py", encoding="utf-8").read())
RC = E + "🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx"
some(RC, """export function windowEngagementToSpec(engagement: WindowEngagement | undefined, onAction: (action: ActionDescriptor) => void): EngagementSpec | undefined {""", """/** ➗️ An option with neither words, icon nor action parts two groups of a toolbar. */
export function engagementSeparatorV1(option: Readonly<{ label?: string; iconId?: unknown; action?: unknown }>): boolean {
  return option.label === undefined && option.iconId === undefined && option.action === undefined;
}

/** 🧰️ The tooltip and accessible name of a toolbar entry: its words, a trailing chord such as `(mod+b)` written as this platform writes it. */
export function engagementOptionNameV1(label: string): string {
  return label.replace(/\\(((?:mod|ctrl|alt|shift)(?:\\+[^()+]+)+)\\)$/u, (_, chord: string) => `(${formatKeybindingShortcut(chord)})`);
}

export function windowEngagementToSpec(engagement: WindowEngagement | undefined, onAction: (action: ActionDescriptor) => void): EngagementSpec | undefined {""")
some(RC, """  const options = engagement.options?.map((option) => ({
    id: option.id,
    label: option.label === undefined ? undefined : uiDataLabel(option.label),
    icon: option.iconId ? <Icon icon={option.iconId} size="small" /> : { kind: "text" as const, text: option.label ?? option.id },
    pressed: option.pressed,
    disabled: option.disabled,
    onPress: option.action
      ? () => {
          onAction(option.action!);
          if (keyed) queueMicrotask(revealActiveSearchInput);
        }
      : undefined,
  }));
""", """  const toolbar = engagement.options?.some(engagementSeparatorV1) ?? false;
  const options = engagement.options?.map((option) => {
    if (engagementSeparatorV1(option)) return { id: option.id, icon: "minus" as const, separator: true };
    const name = toolbar && option.iconId && option.label !== undefined ? engagementOptionNameV1(option.label) : undefined;
    return {
      id: option.id,
      label: option.label === undefined || name !== undefined ? undefined : uiDataLabel(option.label),
      name,
      icon: option.iconId ? <Icon icon={option.iconId} size="small" /> : { kind: "text" as const, text: option.label ?? option.id },
      pressed: option.pressed,
      disabled: option.disabled,
      onPress: option.action
        ? () => {
            onAction(option.action!);
            if (keyed) queueMicrotask(revealActiveSearchInput);
          }
        : undefined,
    };
  });
""")
EN = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎮️Engagement/🟦️.tsx"
some(EN, """  pressed?: boolean;
  disabled?: boolean;
  onPress?: () => void;
}

export interface EngagementStatus {""", """  pressed?: boolean;
  disabled?: boolean;
  onPress?: () => void;
  /** 🏷️ The tooltip and accessible name of an entry shown as its icon alone. */
  name?: string;
  /** ➗️ A line between two groups of entries instead of an entry. */
  separator?: boolean;
}

/** ➗️ The line between two groups of engagement options. */
export function EngagementOptionSeparator(): React.ReactElement {
  return <span role="separator" aria-orientation="vertical" className="mx-half w-px shrink-0 self-stretch bg-border" />;
}

export interface EngagementStatus {""")
some(EN, """              {options!.map((option) => {
                const written = isTextControlIcon(option.icon);
                const actionLabel = written ? undefined : normalizeEngagementActionText(option.label ?? "");
                const compact = compactControlText(option.icon);""", """              {options!.map((option) => {
                if (option.separator) return <EngagementOptionSeparator key={option.id} />;
                const written = isTextControlIcon(option.icon);
                const actionLabel = written || option.name ? undefined : normalizeEngagementActionText(option.label ?? "");
                const compact = compactControlText(option.icon);
                const name = option.name ?? compact.name;""")
some(EN, "aria-label={compact.name ?? actionLabel} {...compactControlName(compact.name)}", "aria-label={name ?? actionLabel} {...compactControlName(name)}")
some(EN, """                {options!.map((option) => {
                  const written = isTextControlIcon(option.icon);
                  const actionLabel = written ? undefined : normalizeEngagementActionText(option.label ?? "");""", """                {options!.map((option) => {
                  if (option.separator) return <EngagementOptionSeparator key={option.id} />;
                  const written = isTextControlIcon(option.icon);
                  const actionLabel = written || option.name ? undefined : normalizeEngagementActionText(option.label ?? "");""")
WN = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx"
web(WN, "compactControlName, compactControlText, isTextControlIcon } from \"../🎮️Engagement/🟦️.tsx\";", "compactControlName, compactControlText, EngagementOptionSeparator, isTextControlIcon } from \"../🎮️Engagement/🟦️.tsx\";")
web(WN, """{quickOptions.map((option) => (
                  <ActionGroupItem""", """{quickOptions.map((option) => option.separator ? <EngagementOptionSeparator key={option.id} /> : (
                  <ActionGroupItem""")
web(WN, "{...compactControlName(compactControlText(option.icon).name)} />", "{...compactControlName(option.name ?? compactControlText(option.icon).name)} />")
RC = E + "🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx"
