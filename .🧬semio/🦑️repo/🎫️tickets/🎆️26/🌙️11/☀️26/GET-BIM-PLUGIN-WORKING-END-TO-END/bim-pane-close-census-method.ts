  /** 🧾 Produces a proof of only the tracked action and control-patch drains. */
  createPaneTrackedCensus(child: DocumentBrowserActorChild, mount: MountTransition, close: MountTransition): Readonly<{capture:()=>object;valid:(proof:object)=>boolean;close:()=>void}> {
    if (!PANE_PATCH_TRACKED_CENSUS_ENABLED) throw Error("pane-close-census-disabled");
    const early=this.paneEarlyClose, owner=this.panePatchDrainOwner, actions=this.mountActions;
    if(!early||!owner||!actions||early.child!==child||owner.child!==child||early.drain!==owner.drain||early.receiver!==owner.receiver||actions.receiver!==early.receiver)throw Error("pane-close-census-owner");
    const control=early.fences.spentControl(child,mount,close);
    const current=()=>{if(this.paneEarlyClose!==early||this.panePatchDrainOwner!==owner||this.mountActions!==actions)throw Error("pane-close-census-retired");early.fences.assertSpent(child,mount,control)};
    const tracked=new PaneCloseTrackedCensus(child,mount,close,control,current,actions,owner.drain);
    return Object.freeze({capture:()=>tracked.capture(child,control),valid:(proof:object)=>tracked.valid(child,control,proof),close:()=>tracked.close()});
  }

