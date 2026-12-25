"""⚡️ The selects of an engagement in the folded window's quick actions row. Runs on the stage (older window element) and on the rebased tree."""
U = "🧰️framework/🔨️modules/🖱️ui/"

r = U + "🧱️elements/🎮️Engagement/🟦️.tsx"
edit(r, """/** 🔝️ Top-aligned engagement""", """/** ⚡️ One select of the quick actions row: its name labels the control, its value is what shows. */
export function EngagementQuickSelect({ control }: { readonly control: EngagementSelectControl }): React.ReactElement | null {
  const selectLabel = useLabel("ui.common.select");
  if (!control.items.length) return null;
  return (
    <Select id={control.id ?? "engagement-control.quick-select"} value={control.value} onValueChange={(value) => control.onChange?.(value)} disabled={control.disabled}>
      <SelectTrigger aria-label={control.label} title={control.label} className="h-medium w-auto max-w-[8rem] shrink-0 bg-background" size="sm">
        <SelectValue placeholder={control.placeholder ?? selectLabel} />
      </SelectTrigger>
      <SelectContent>
        {control.items.map((item) => (
          <SelectItem key={item.id} value={item.value}>
            {item.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

/** 🔝️ Top-aligned engagement""")


r = U + "🧱️elements/🪟️Window/🟦️.tsx"
older = "compactControlText" not in read(r)
if older:
    edit(r, """import { type EngagementSpec, Engagement, isTextControlIcon } from "../🎮️Engagement/🟦️.tsx";""", """import { type EngagementSpec, Engagement, EngagementQuickSelect, isTextControlIcon } from "../🎮️Engagement/🟦️.tsx";""")
else:
    edit(r, """Engagement, compactControlName, compactControlText, isTextControlIcon } from "../🎮️Engagement/🟦️.tsx";""", """Engagement, EngagementQuickSelect, compactControlName, compactControlText, isTextControlIcon } from "../🎮️Engagement/🟦️.tsx";""")
edit(r, """  const quickActionsRef = reactHostPort.useRef<HTMLDivElement | null>(null);""", """  const quickSelects = mobile ? [] : (engagement?.controls?.filter((control) => control.kind === "select") ?? []);
  const quickActionsRef = reactHostPort.useRef<HTMLDivElement | null>(null);""")
edit(r, """!quickActionsCovered && %s ? (""" % ("engagement?.options?.length" if older else "quickOptions.length"), """!quickActionsCovered && (%s || quickSelects.length) ? (""" % ("engagement?.options?.length" if older else "quickOptions.length"))
edit(r, """              <ActionGroup id={childElementId("framework.window", id, "engagement", "quick")} data-shared-border-edges="right bottom left">""", """              {quickSelects.map((control) => (
                <EngagementQuickSelect key={control.id} control={control} />
              ))}
              <ActionGroup id={childElementId("framework.window", id, "engagement", "quick")} data-shared-border-edges="right bottom left">""")
if older:
    edit(r, """                {engagement.options.map((option) => (""", """                {engagement?.options?.map((option) => (""")
