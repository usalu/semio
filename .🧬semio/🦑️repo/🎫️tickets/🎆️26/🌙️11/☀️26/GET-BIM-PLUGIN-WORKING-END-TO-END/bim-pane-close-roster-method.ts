  /** 🪟 Captures only the authenticated pending-close control roster. */
  capturePanePatchCloseControl(child: DocumentBrowserActorChild, mount: MountTransition, close: MountTransition): PanePatchTurnScope {
    if (!PANE_PATCH_EARLY_CLOSE_ENABLED) throw Error("pane-close-roster-disabled");
    const captured=this.capturePaneLifecycleOwner(child,mount,close), early=this.paneEarlyClose, owner=this.panePatchDrainOwner,
      receiver=this.mountPaintReceiver(), previous=this.announcedWindowRoster, oldView=this.renderedViewState,
      target=this.artifact.browserActorViewState, observed=this.observedWindows;
    if(!early||!owner||!receiver||early.child!==child||owner.child!==child||early.receiver!==receiver||owner.receiver!==receiver||early.drain!==owner.drain||!previous||previous.generation!==this.generation||previous.view!==oldView||!target||this.paintingWindowRoster!==null)throw Error("pane-close-roster-unavailable");
    const next=projectBrowserActorWindowRosterV1(target,this.windowKeys);
    const equal=(rows:readonly {id:string;windowKindId:string}[])=>rows.length===next.length&&rows.every((row,i)=>row.id===next[i]?.id&&row.windowKindId===next[i]?.windowKindId);
    if(observed.size!==next.length||next.some(row=>observed.get(row.id)!==row.windowKindId))throw Error("pane-close-roster-unavailable");
    const verify=()=>{
      captured.assertCurrent();
      if(this.paneEarlyClose!==early||this.panePatchDrainOwner!==owner||this.mountPaintReceiver()!==receiver||this.announcedWindowRoster!==previous||this.renderedViewState!==oldView||this.artifact.browserActorViewState!==target||this.observedWindows!==observed||this.paintingWindowRoster!==null||observed.size!==next.length||next.some(row=>observed.get(row.id)!==row.windowKindId)||!equal(projectBrowserActorWindowRosterV1(target,this.windowKeys)))throw Error("pane-close-roster-retired");
    };
    return capturePaneCloseControlScope(mount,close,previous.windows,next,this.surfaceKeys,()=>receiver.snapshotPendingClose(mount,close),verify);
  }

