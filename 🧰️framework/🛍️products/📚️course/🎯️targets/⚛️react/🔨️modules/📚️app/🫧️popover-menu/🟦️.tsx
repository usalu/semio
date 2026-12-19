/** 🫧️ The popover of the bar's menus (the connection details, the phone's more menu), a chunk of its own: the popover and the dialog layer it joins stay out of the entry script, and the bar shows the plain trigger until this chunk has arrived.
 *
 * @see ../🟦️.tsx — the bar that wishes it at idle time
 */

import type { ReactElement, ReactNode } from "react";
import { Popover, PopoverContent, PopoverTrigger } from "@semio-tech/ui-react/chrome";

/** 🧩️ `trigger` opening a bottom-end popover of the course, named `label`, holding `children`. */
export function PopoverMenu(props: { readonly open: boolean; readonly onOpenChange: (open: boolean) => void; readonly trigger: ReactElement; readonly label: string; readonly children: ReactNode }): ReactElement {
  return (
    <Popover open={props.open} onOpenChange={props.onOpenChange}>
      <PopoverTrigger asChild>{props.trigger}</PopoverTrigger>
      <PopoverContent side="bottom" align="end" sideOffset={0} aria-label={props.label} className="course-popover">
        {props.children}
      </PopoverContent>
    </Popover>
  );
}
