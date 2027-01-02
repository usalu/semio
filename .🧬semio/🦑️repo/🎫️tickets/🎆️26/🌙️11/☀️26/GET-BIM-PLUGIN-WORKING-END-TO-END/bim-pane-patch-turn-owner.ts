/** 🧷 Binds a captured turn to its exact child and opaque caller handle. */
export class PanePatchTurnOwner<T> {
 private active: { child:object; handle:object; hooks:T } | null = null;
 open(child:object,handle:object,hooks:T):void {if(this.active)throw Error("pane-patch-turn-overlap");this.active={child,handle,hooks}}
 access(child:object,handle:object | undefined):T | null {const active=this.active;if(!active)return null;if(active.child!==child||active.handle!==handle)throw Error("pane-patch-turn-foreign");return active.hooks}
 leave(handle:object):void {if(!this.active||this.active.handle!==handle)throw Error("pane-patch-turn-foreign");this.active=null}
}
