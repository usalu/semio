/** 🏗️ Routes supported IFC4 walls through the existing guarded wall-depth interface. */
import assert from "node:assert/strict";

function replace(source: string, before: string, after: string): string {
  assert.equal(source.split(before).length, 2, "IFC4 wall client source anchor");
  return source.replace(before, () => after);
}

/** 🪟 Updates the depth inspector and visible review of derived quantities. */
export function applyIfc4RailDepthApp(source: string): string {
  source = replace(source, 'const wallDepthUnits=new WeakMap<Model,number>();',
    'const wallDepthUnits = new WeakMap<Model,{product:string;scale10:number}>();\n' +
    'function isEarlierWallDepth(edition: string | undefined, type: string | undefined): boolean {\n' +
    '  return (edition === "IFC2X3" || edition === "IFC4") && type === "IFCWALLSTANDARDCASE";\n' +
    '}');
  source = replace(source,
    'apply.after(depthInspect,depthInspection,depthLabel,depthInput,depthApply);',
    'const depthQuantityNote = document.createElement("p");\n' +
    'depthQuantityNote.id = "ifc-depth-quantity-note";\n' +
    'apply.after(depthInspect,depthInspection,depthLabel,depthInput,depthApply,depthQuantityNote);');
  source = replace(source,
    'const wallDepthVisible=source?.edition==="IFC2X3"&&selected?.typeName==="IFCWALLSTANDARDCASE";const depthVisible=wallDepthVisible||source?.edition==="IFC4"&&selected?.typeName==="IFCCOLUMN";',
    'const wallDepthVisible=isEarlierWallDepth(source?.edition,selected?.typeName);\n' +
    'const columnDepthVisible=source?.edition==="IFC4"&&selected?.typeName==="IFCCOLUMN";\n' +
    'const depthVisible=wallDepthVisible||columnDepthVisible;\n' +
    'const reviewedWall=model&&wallDepthVisible?wallDepthUnits.get(model):undefined;\n' +
    'const wallReady=reviewedWall!==undefined&&reviewedWall.product===committedEntity;\n' +
    'depthQuantityNote.hidden=!(wallReady&&wallDepthVisible&&source?.edition==="IFC4");\n' +
    'depthQuantityNote.textContent=locale==="de"?"Die Änderung aktualisiert auch die berechnete Höhe, Seitenflächen und Volumen.":"Applying depth also updates the derived height, side areas, and volumes.";\n' +
    'if(depthQuantityNote.hidden)depthInput.removeAttribute("aria-describedby");\n' +
    'else depthInput.setAttribute("aria-describedby",depthQuantityNote.id);\n' +
    '  ');
  source = replace(source,
    'const inspectionKey=depthVisible?String(committedEntity)+":"+String(source?.session.revision)',
    'const depthRevision=source&&source.edition!=="IFC4X3_ADD2"?source.session.revision:undefined;const inspectionKey=depthVisible?String(committedEntity)+":"+String(depthRevision)');
  source = replace(source,
    '&&!!source.session.revision&&!!model.placed',
    '&&!!depthRevision&&!!model.placed');
  source = replace(source,
    '(source.edition==="IFC4"||wallDepthVisible&&wallDepthUnits.has(model))',
    '(columnDepthVisible||wallDepthVisible&&wallReady)');
  source = replace(source,
    'inspectedWallUnit=model&&wallDepthVisible?wallDepthUnits.get(model):undefined',
    'inspectedWallUnit=wallReady?reviewedWall?.scale10:undefined');
  source = replace(source,
    'const result=await (source.edition==="IFC2X3"?source.session.inspectWallDepthAtRevision',
    'const wall=isEarlierWallDepth(source.edition,current.entities.get(id)?.typeName);const result=await (wall?source.session.inspectWallDepthAtRevision');
  source = replace(source,
    'if(source.edition==="IFC2X3"){wallDepthUnits.set(current,result.scale10);updateControls();}',
    'if(wall){wallDepthUnits.set(current,{product:id,scale10:result.scale10});updateControls();}');
  source = replace(source,
    'const product=BigInt(id);if(source.edition==="IFC2X3"){const command={kind:"setWallDepth",product,value}',
    'const product=BigInt(id);if(isEarlierWallDepth(source.edition,current.entities.get(id)?.typeName)){const command={kind:"setWallDepth",product,value:source.edition==="IFC4"&&value.startsWith(".")?"0"+value:value}');
  return replace(source,
    '(source.edition==="IFC2X3"?source.session.historyWallDepthStaged(command.kind as "undo"|"redo",stage,fresh,control):source.session.historyDepthStaged(command.kind as "undo"|"redo",stage,fresh,control))',
    'source.session.historyDepthStaged(command.kind as "undo"|"redo",stage,fresh,control)');
}

/** 📬 Prepares the top history event before choosing its geometry publication route. */
export function applyIfc4RailDepthEdition(source: string): string {
  source = replace(source, 'inspectWallDepthAtRevision(revision:string,product:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC2X3"||',
    'inspectWallDepthAtRevision(revision:string,product:bigint,requestId:string,control:IfcIoControl){if((this.#edition!=="IFC2X3"&&this.#edition!=="IFC4")||');
  source = replace(source,
    'Promise<boolean>{if(this.#edition!=="IFC2X3"||!expectedRevision||edit.kind!=="setWallDepth"',
    'Promise<boolean>{if((this.#edition!=="IFC2X3"&&this.#edition!=="IFC4")||!expectedRevision||edit.kind!=="setWallDepth"');
  const start = source.indexOf("  historyDepthStaged(");
  const end = source.indexOf("  forkIdentifierAtRevision(",start);
  assert.ok(start >= 0 && end > start && source.slice(start,end).includes("  historyWallDepthStaged("));
  return source.slice(0,start) + `
  historyDepthStaged(
    direction: "undo" | "redo",
    stage: (scene:GeometryScene, representation:bigint) => Promise<(change:Extract<EditionChange,{kind:"wall-depth"|"column-depth"}>)=>void>,
    fresh: () => boolean,
    control: IfcIoControl,
  ): Promise<EditionChange|undefined> {
    return this.#ordered(control,async owned => {
      if (this.#edits.length >= 16384) throw Error("ifc.depth.capacity");
      await this.#resume(owned);
      const revision = this.#state!.revision;
      if (!fresh()) throw Error("ifc.depth.stale");
      const hadWallEdits = this.#edition === "IFC2X3" || this.#edits.some(edit => edit.kind === "setWallDepth");
      const wall = hadWallEdits ? await this.#request({kind:"prepare-wall-depth-history",revision,direction},owned) : undefined;
      if (wall && wall.kind !== "wall-depth-prepared" &&
        (wall.kind !== "wall-depth-history-prepared" || wall.revision !== revision || wall.nonDepth !== true)) {
        throw Error("ifc.depth.preparation");
      }
      const prepared = wall?.kind === "wall-depth-prepared" ? wall : this.#edition === "IFC4"
        ? await this.#request({kind:"prepare-column-depth-history",revision,direction},owned) : undefined;
      if (!prepared || prepared.kind === "column-depth-history-prepared" && prepared.revision === revision && prepared.nonDepth === true) {
        owned.signal?.throwIfAborted();
        if (this.#state!.revision !== revision || !fresh()) throw Error("ifc.depth.stale");
        return this.#edit({kind:direction},owned,revision);
      }
      if ((prepared.kind !== "wall-depth-prepared" && prepared.kind !== "column-depth-prepared") ||
          prepared.revision !== revision || "unchanged" in prepared || prepared.scene.status !== "complete" ||
          prepared.scene.meshes.length !== 1 || prepared.scene.meshes[0]?.product !== prepared.product ||
          prepared.scene.meshes[0]?.representation !== prepared.representation) {
        throw Error("ifc.depth.preparation");
      }
      const kind = prepared.kind === "wall-depth-prepared" ? "wall-depth" : "column-depth";
      const publish = await stage(prepared.scene,prepared.representation);
      owned.signal?.throwIfAborted();
      if (this.#state!.revision !== revision || !fresh()) throw Error("ifc.depth.stale");
      const response = await this.#request({
        kind: kind === "wall-depth" ? "commit-wall-depth" : "commit-column-depth",
        revision,token:prepared.token,
      },owned);
      const change = response.kind === "edited" ? response.change : undefined;
      const signature = (scene:GeometryScene) => JSON.stringify(scene.meshes.map(mesh => [
        mesh.product.toString(),mesh.representation.toString(),mesh.vertices,mesh.triangles,
      ]));
      if (response.kind !== "edited" || !change || !("kind" in change) || change.kind !== kind ||
          change.id !== prepared.solid || change.product !== prepared.product ||
          change.representation !== prepared.representation || change.sourceOriginal !== prepared.sourceOriginal ||
          signature(change.scene) !== signature(prepared.scene) || response.state.revision === revision || !fresh()) {
        this.#closeWorker();
        return;
      }
      this.#edits.push({kind:direction});
      this.#state = response.state;
      publish(change);
      return change;
    });
  }
` + source.slice(end);
}
