  /** 🪪 Waits for the exact initial fence before issuing a one-use control proof. */
  async preparePanePatchCloseControl(child: DocumentBrowserActorChild, mount: MountTransition, close: MountTransition, signal: AbortSignal): Promise<void> {
    if (!PANE_PATCH_EARLY_CLOSE_ENABLED) throw Error("pane-close-control-disabled");
    const early=this.paneEarlyClose, owner=this.panePatchDrainOwner;
    if(!early||!owner||early.child!==child||early.drain!==owner.drain||early.receiver!==owner.receiver)throw Error("pane-close-fence-unavailable");
    await early.fences.grant(child,mount,close,signal);
  }

  enqueuePanePatchCloseControl<T>(child: DocumentBrowserActorChild, mount: MountTransition, close: MountTransition, work:(turn:object)=>Promise<T>, lanes:{enqueuePaneCloseControl<U>(child:DocumentBrowserActorChild,mount:MountTransition,proof:object,work:(turn:object)=>Promise<U>,finished:(confirmed:boolean)=>void):Promise<U>}):Promise<T> {
    if(!PANE_PATCH_EARLY_CLOSE_ENABLED) return Promise.reject(Error("pane-close-control-disabled"));
    const early=this.paneEarlyClose, owner=this.panePatchDrainOwner;
    if(!early||!owner||early.child!==child||early.drain!==owner.drain||early.receiver!==owner.receiver)return Promise.reject(Error("pane-close-fence-unavailable"));
    const proof=early.fences.control(child,mount,close);
    return lanes.enqueuePaneCloseControl(child,mount,proof,work,confirmed=>early.fences.finishControl(child,mount,proof,confirmed));
  }

