/** 📱️ The mode menu of the phone navbar. */
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@semio-tech/ui/elements/Select";
import type { IconName } from "@semio-tech/ui/elements/Icons";

/** 🧭️ One mode of the open app, already labelled in the reader's language. */
export interface MobileModeChoice {
  readonly id: string;
  readonly text: string;
  readonly iconId?: string;
}

/** 📱️ Every mode behind one named, 44 px high menu, for a bar too narrow for a segmented control; `null` below two modes.
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/combobox/ */
export function MobileModeMenu({ label, modes, activeModeId, keyshortcuts, onModeChange }: { readonly label: string; readonly modes: readonly MobileModeChoice[]; readonly activeModeId: string; readonly keyshortcuts?: string; readonly onModeChange: (modeId: string) => void }) {
  if (modes.length <= 1) return null;
  return (
    <Select id="playground.navbar.modes.menu.select" value={activeModeId} onValueChange={onModeChange}>
      <SelectTrigger id="playground.navbar.modes.menu" aria-label={label} aria-keyshortcuts={keyshortcuts} size="sm" className="h-full w-fit min-w-0 max-w-[10rem]" style={{ minBlockSize: "2.75rem", minInlineSize: "2.75rem" }}>
        <SelectValue placeholder={label} className="min-w-0 truncate" />
      </SelectTrigger>
      <SelectContent>
        {modes.map((mode) => (
          <SelectItem key={mode.id} value={mode.id} icon={mode.iconId as IconName | undefined} className="min-h-[2.75rem]">
            {mode.text}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
