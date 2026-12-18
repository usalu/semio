import assert from "node:assert/strict";
import expected from "./sdk-current-surface.json" with { type: "json" };
import probes from "./sdk-static-probes.json" with { type: "json" };

export function verifySdkSurface(surface) {
  for (const [family, entries] of Object.entries(expected)) {
    assert(Array.isArray(surface[family]), `Missing SDK ${family} inventory`);
    assert.deepEqual([...surface[family]].sort(), [...entries].sort(), `SDK ${family} identifiers`);
  }
}

async function identifiers(fetch, field, key) {
  const entries = [];
  const cursors = new Set();
  let cursor;
  do {
    const result = await fetch(cursor === undefined ? undefined : { cursor });
    assert(Array.isArray(result[field]), `Expected SDK ${field} entries`);
    entries.push(...result[field].map(entry => entry[key]));
    cursor = result.nextCursor;
    if (cursor === undefined) break;
    assert(typeof cursor === "string" && cursor.length > 0 && !cursors.has(cursor), `Invalid SDK ${field} cursor`);
    cursors.add(cursor);
  } while (true);
  return entries.sort();
}

export async function collectSdkSurface(client, options) {
  return {
    tools: await identifiers(params => client.listTools(params, options), "tools", "name"),
    resources: await identifiers(params => client.listResources(params, options), "resources", "uri"),
    resourceTemplates: await identifiers(params => client.listResourceTemplates(params, options), "resourceTemplates", "uriTemplate"),
    prompts: await identifiers(params => client.listPrompts(params, options), "prompts", "name"),
  };
}

export async function probeSdkReadSurface(client, options) {
  const resources = await Promise.all(probes.resources.map(async ({uri, unavailable}) => {
    try {
      const {contents} = await client.readResource({uri}, options);
      assert(contents.length > 0 && contents.every(item => item.uri === uri), uri);
      return {uri, outcome: "read"};
    } catch (error) {
      if (!unavailable || error?.data?.gatewayCode !== unavailable) throw error;
      return {uri, outcome: unavailable};
    }
  }));
  const prompts = await Promise.all(expected.prompts.map(async name => {
    const replies = await Promise.all(probes.locales.map(locale => client.getPrompt({name, arguments: {locale}}, options)));
    assert(replies.every(reply => reply.messages.length > 0), name);
    assert.notDeepEqual(replies[0].messages, replies[1].messages, name);
    return {name, locales: probes.locales};
  }));
  return {resources, prompts};
}
