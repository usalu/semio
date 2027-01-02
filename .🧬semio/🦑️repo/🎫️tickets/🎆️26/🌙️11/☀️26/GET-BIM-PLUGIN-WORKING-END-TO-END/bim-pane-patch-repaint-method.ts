  /** 🪟 Pins the previous and incoming verified roster for one host repaint. */
  capturePanePatchRepaint(child: DocumentBrowserActorChild): PanePatchTurnScope {
    if (!PANE_PATCH_PROVIDER_ENABLED) throw Error("pane-repaint-disabled");
    const lifetime=this.lifetime,target=this.artifact.browserActorViewState,previous=this.announcedWindowRoster,oldView=this.renderedViewState,receiver=this.mountPaintReceiver(),observed=this.observedWindows,client=this.artifact.openClientInstanceId,fields=this.lease.fields(),surfaceId=fields.surface.surfaceId;
    if(!lifetime||!target||typeof client!=="string"||!client||lifetime.activationGeneration!==this.generation||(receiver?this.mountOwnerChild!==child:this.mountOwnerChild!==null||this.mountActions!==null)||(previous?previous.generation!==this.generation||previous.view!==oldView:oldView!==null))throw Error("pane-repaint-owner");
    const next=projectBrowserActorWindowRosterV1(target,this.windowKeys);
    const equal=(rows:readonly {id:string;windowKindId:string}[])=>rows.length===next.length&&rows.every((row,i)=>row.id===next[i]?.id&&row.windowKindId===next[i]?.windowKindId);
    if(observed.size!==next.length||next.some(row=>observed.get(row.id)!==row.windowKindId))throw Error("pane-repaint-roster-unavailable");
    const verify=()=>{
      const now=this.lease.fields(),painting=this.paintingWindowRoster,announced=this.announcedWindowRoster;
      if(!this.ownsCurrentChild(child)||this.lifetime!==lifetime||this.generation!==lifetime.activationGeneration||this.artifact.openClientInstanceId!==client||this.artifact.browserActorViewState!==target||this.observedWindows!==observed||observed.size!==next.length||next.some(row=>observed.get(row.id)!==row.windowKindId)||!equal(projectBrowserActorWindowRosterV1(target,this.windowKeys))||this.mountPaintReceiver()!==receiver||(receiver?this.mountOwnerChild!==child:this.mountOwnerChild!==null||this.mountActions!==null)||now.scope.spaceId!==this.scope.spaceId||now.scope.documentId!==this.scope.documentId||now.surface.surfaceId!==surfaceId||painting!==null&&(painting.generation!==this.generation||painting.view!==target||!equal(painting.windows))||!(announced===previous&&this.renderedViewState===oldView||announced!==null&&announced.generation===this.generation&&announced.view===target&&this.renderedViewState===target&&equal(announced.windows)))throw Error("pane-repaint-retired");
    };
    return capturePanePatchRepaint(previous?.windows??null,next,this.surfaceKeys,()=>receiver?receiver.snapshotCurrent():[],verify);
  }

