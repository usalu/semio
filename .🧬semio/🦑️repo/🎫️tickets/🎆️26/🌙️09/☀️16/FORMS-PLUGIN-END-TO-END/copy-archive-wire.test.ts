import {test, expect} from "bun:test";
import {encodeAppCommand,decodeAppCommand} from "@semio-tech/framework/app-channel";
import vector from "../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📡️channel/🧲️document-archive-merge.json";

test("copy archive command matches the shared native wire vector",()=>{
 const archive={parent_pack:Uint8Array.from(vector.archive.parent_pack),parent_spr:Uint8Array.from(vector.archive.parent_spr),members:vector.archive.members};
 const command={CopyDocumentArchive:{seq:vector.seq,archive}};
 expect(Buffer.from(encodeAppCommand(command)).toString("hex")).toBe(vector.CopyDocumentArchive);
 expect(decodeAppCommand(Uint8Array.from(Buffer.from(vector.CopyDocumentArchive,"hex")))).toEqual(command);
});
