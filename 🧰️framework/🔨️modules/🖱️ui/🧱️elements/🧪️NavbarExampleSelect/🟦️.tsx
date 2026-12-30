// #region 🧲️Header
// 💻️ framework/ui/elements/NavbarExampleSelectcomponent.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// 2026 Kinan Sarakbi <kinan.sarak@gmail.com>
// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
// #endregion 🧲️Header

// #region 🔌️Adapters
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "../🔽️Select/🟦️.tsx";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";
import { type UiLabel } from "../🎗️UiLabel/🟦️.tsx";
import { useLabel } from "../🏷️Label/🟦️.tsx";
import { Icon, type IconName } from "../🔣️Icons/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🧪️NavbarExampleSelect
/** ∅ Sentinel id for the navbar “No example” row. */
const NAVBAR_NO_EXAMPLE_ID = "__none__";

/** 🧹️ Maps navbar sentinel / legacy empty ids to the canonical blank example id (`""`). */
function normalizePlaygroundExampleId(exampleId: string): string {
  return !exampleId || exampleId === NAVBAR_NO_EXAMPLE_ID || exampleId === "empty" ? "" : exampleId;
}

/** 🧪️ One selectable example row for {@link NavbarExampleSelect}. */
export interface NavbarExampleOption {
  readonly id: string;
  readonly label: string;
  readonly icon: IconName;
}

/** ⚙️ Props for {@link NavbarExampleSelect}. */
export interface NavbarExampleSelectProps {
  readonly id: string;
  readonly label?: UiLabel;
  readonly value: string;
  readonly commitSequence?: number;
  readonly options: readonly NavbarExampleOption[];
  readonly onValueChange: (exampleId: string) => void;
  readonly className?: string;
  readonly includeNoExample?: boolean;
  /** 📛️ The name of the document on screen, where the trigger shows it in place of the choice. */
  readonly documentName?: string | null;
}

/** 🎮️ Center-navbar dropdown for switching playground examples (kits, graphs, shape sources).
 *
 * 🆔️ `id` names the TRIGGER — the combobox the user presses and the one element whose text is the
 * active example's label — matching the wgpu shell, which handles a press on the bare control id
 * `playground.navbar.fixture` (`🐚️Shell/🎯️targets/🧊️wgpu/🦀️.rs`). It used to be spent on
 * `${id}.label`/`${id}.select`/`${id}.trigger` only, so `#playground.navbar.fixture` resolved to
 * nothing at all and every reader fell back to the first `[role="combobox"]` in the document (the
 * history panel's command filter on this shell) — ticket 26/09/02/PUZZLE-3D-END-TO-END wave B30.
 * The accessible label names the control while its visible text shows the active example. A choice opens another
 * document, so the trigger does not take the focus back: it would keep the next tool keys for its own type-ahead. */
function NavbarExampleSelect({ id, label, value, commitSequence, options, onValueChange, className, includeNoExample = false, documentName }: NavbarExampleSelectProps) {
  const exampleLabel = useLabel("ui.common.example");
  const noExampleLabel = useLabel("ui.common.noExample");
  const resolvedLabel = label ?? exampleLabel;
  const resolvedOptions = reactHostPort.useMemo(() => {
    const withoutSentinels = options.filter((row) => row.id !== NAVBAR_NO_EXAMPLE_ID && row.id !== "empty");
    if (!includeNoExample) return withoutSentinels;
    return [{ id: NAVBAR_NO_EXAMPLE_ID, label: noExampleLabel, icon: "eye-off" as IconName }, ...withoutSentinels];
  }, [includeNoExample, options, noExampleLabel]);
  const choseRef = reactHostPort.useRef(false);
  if (resolvedOptions.length === 0) return null;
  const resolvedValue = !value || value === NAVBAR_NO_EXAMPLE_ID ? (includeNoExample ? NAVBAR_NO_EXAMPLE_ID : "") : value;
  const namedDocument = documentName || null;
  const selectedOption = namedDocument === null ? resolvedOptions.find((row) => row.id === resolvedValue) : undefined;
  return (
    <Select
      id={`${id}.select`}
      value={resolvedValue}
      onValueChange={(next) => {
        choseRef.current = true;
        onValueChange(normalizePlaygroundExampleId(next));
      }}
    >
      <SelectTrigger aria-label={resolvedLabel} data-commit-sequence={commitSequence} className={cn("h-medium w-full min-w-0 max-w-md [[data-slot=navbar]_&]:w-fit [[data-slot=navbar]_&]:max-w-[12rem]", className)} id={id} size="sm">
        <span className="flex min-w-0 flex-1 items-center gap-single">
          {selectedOption ? <span data-slot="navbar-example-icon" className="inline-flex shrink-0"><Icon icon={selectedOption.icon} size="small" /></span> : null}
          {namedDocument === null ? <SelectValue placeholder={resolvedLabel} className="min-w-0 truncate" /> : <span data-slot="select-value" className="min-w-0 truncate">{namedDocument}</span>}
        </span>
      </SelectTrigger>
      <SelectContent
        onCloseAutoFocus={(event) => {
          if (choseRef.current) event.preventDefault();
          choseRef.current = false;
        }}
      >
        {resolvedOptions.map((row) => (
          <SelectItem key={row.id} value={row.id} icon={row.icon}>
            <span className="truncate">{row.label}</span>
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

export { NavbarExampleSelect };
// #endregion 🧪️NavbarExampleSelect
