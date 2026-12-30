import assert from "node:assert/strict";
export async function installFolderReattachWitness(page) {
  await page.route(/renderer-B8_sSoG8\.js$/, async route => {
    const response = await route.fetch();
    const source = await response.text();
    const reconnect = 'if(we.current.add(Me),Pe.kind==="reconnect")return void J({kind:"folder",path:Pe.binding.folder.path,documentId:Pe.binding.documentId},Ae);';
    assert.equal(source.split(reconnect).length, 2);
    const observe = 'if(we.current.add(Me),Pe.kind==="reconnect"){console.log("ARCHIVE_FOLDER_RECONNECT "+JSON.stringify({instance:se.instanceId,holds:Ae,documentId:Pe.binding.documentId}));if(Ae)return;return void J({kind:"folder",path:Pe.binding.folder.path,documentId:Pe.binding.documentId},Ae);}';
    await route.fulfill({ response, body: source.replace(reconnect, observe) });
  });
}
