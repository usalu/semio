import { selectedNameStage, type NameFrontier, type NamePublication, type NameStage } from "./native-name-visible-candidate.ts";

/** 🪪 Holds a selection identity installed exclusively by the owning committed renderer. */
export class NameResidentOwner {
  #resident?: { readonly identity: object; readonly publication: NamePublication };
  install(publication: NamePublication): object {
    const identity = Object.freeze({});
    this.#resident = { identity, publication: Object.freeze({ ...publication }) };
    return identity;
  }
  activate(identity: object, live: NameFrontier, signal?: AbortSignal): NameStage | undefined {
    const resident = this.#resident;
    if (signal?.aborted || !resident || resident.identity !== identity) return undefined;
    return selectedNameStage(resident.publication, live);
  }
  retire(): void { this.#resident = undefined; }
}
