  /** 🧷 Installs an exact close fence before the receiver begins its asynchronous settlement. */
  private admitPanePatchEarlyClose(child: DocumentBrowserActorChild, receiver: MountReceiver, mount: MountTransition, close: MountTransition): void {
    if (!PANE_PATCH_EARLY_CLOSE_ENABLED) return;
    const owner = this.panePatchDrainOwner;
    if (!owner || owner.child !== child || owner.receiver !== receiver || this.mountOwnerChild !== child || this.mountPaintReceiver() !== receiver) throw Error("pane-close-fence-unavailable");
    if (!this.paneEarlyClose) {
      const current = () => {
        const fields = this.lease.fields();
        if (!this.ownsCurrentChild(child) || this.panePatchDrainOwner !== owner || this.mountOwnerChild !== child || this.mountPaintReceiver() !== receiver || this.lifetime !== owner.lifetime || this.generation !== owner.lifetime.activationGeneration || this.artifact.openClientInstanceId !== owner.client || fields.scope.spaceId !== owner.scope.spaceId || fields.scope.documentId !== owner.scope.documentId || fields.surface.surfaceId !== owner.surfaceId) throw Error("pane-close-fence-owner-retired");
      };
      this.paneEarlyClose = { child, receiver, drain: owner.drain, fences: new PaneEarlyCloseFences(child, receiver, current, exact => owner.drain.fence(child, exact)) };
    }
    const early = this.paneEarlyClose;
    if (early.child !== child || early.receiver !== receiver || early.drain !== owner.drain) throw Error("pane-close-fence-owner-retired");
    early.fences.admit(child, mount, close);
  }

  private async waitPanePatchEarlyClose(child: DocumentBrowserActorChild, mount: MountTransition, close: MountTransition): Promise<void> {
    if (!PANE_PATCH_EARLY_CLOSE_ENABLED) return;
    const early = this.paneEarlyClose, owner = this.panePatchDrainOwner;
    if (!early || !owner || early.child !== child || early.drain !== owner.drain || early.receiver !== owner.receiver) throw Error("pane-close-fence-unavailable");
    await early.fences.wait(child, mount, close);
  }

