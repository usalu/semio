/** ✋️ The question sign-out asks while the hub has not acknowledged every edit, on the framework modal: focus starts on
 * staying signed in, Escape stays, and the rest of the shell is inert until the person chooses. */
import type { ReactElement } from "../../⚛️react-port/🟦️.ts";
import { Button, Dialog, DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogTitle, SharedBorderRow, useLabel } from "@semio-tech/ui-react";
import { hubUiLabel } from "../🌐️ui-labels/🟦️.ts";

export function HubSignOutGuard({ edits, onStay, onDiscard }: Readonly<{ edits: number | null; onStay(): void; onDiscard(): void }>): ReactElement | null {
  const title = useLabel(hubUiLabel("os.hub.signOutGuard.title"));
  const body = useLabel(hubUiLabel("os.hub.signOutGuard.body"), { edits: edits ?? 0 });
  const stay = useLabel(hubUiLabel("os.hub.signOutGuard.stay"));
  const discard = useLabel(hubUiLabel("os.hub.signOutGuard.discard"));
  if (edits === null) return null;
  return (
    <Dialog open onOpenChange={(open) => { if (!open) onStay(); }}>
      <DialogPortal>
        <DialogOverlay />
        <DialogContent role="alertdialog" showCloseButton={false} className="block z-dialog gap-0 p-0 sm:max-w-sm" data-semio-sign-out-guard="">
          <div className="flex flex-col gap-single p-double">
            <DialogTitle className="text-sm font-medium">{title}</DialogTitle>
            <DialogDescription className="text-xs">{body}</DialogDescription>
          </div>
          <SharedBorderRow wrap edges={["top"]}>
            <Button id="os.hub.signOutGuard.stay" icon="check" className="min-w-0 flex-auto" text={stay} onClick={onStay} />
            <Button id="os.hub.signOutGuard.discard" icon="triangle-alert" variant="outline" className="min-w-0 flex-auto" text={discard} onClick={onDiscard} />
          </SharedBorderRow>
        </DialogContent>
      </DialogPortal>
    </Dialog>
  );
}
